//! The AppKit side: view, window, and text field classes, and the events they hand to the application. Everything here
//! runs on the main thread; only `later` may be called from another one.
use crate::base::{HDC, HWND, POINT, RECT};
use crate::keyboard::{self, *};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_graphics::CGContext;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::Rc;

/// What happened. Positions are pixels from the top left of the window's content.
pub enum Event<'a> {
    Paint(HWND, HDC),
    /// The size changed, or the window went to the Dock (`true`) or came back.
    Size(bool),
    Moved,
    /// This window has the keyboard now, or lost it.
    Active(HWND, bool),
    Dpi(u32),
    /// Dark or light mode of macOS changed.
    Theme,
    /// Button 0 is the left one, 1 the middle one, 2 the right one. Last: how many clicks in a row.
    Down(HWND, i32, i32, u8, isize),
    Up(HWND, i32, i32),
    Move(HWND, i32, i32, bool),
    Leave(HWND),
    /// 120 for one notch of a mouse wheel.
    Wheel(i32),
    /// The side buttons of a mouse: back, or forward.
    Side(bool),
    /// A key, before anything else sees it: the window or box with the focus. Answer `true` to keep it.
    Before(HWND, u16, &'a NSEvent),
    /// A key nobody else wanted.
    Key(HWND, u16),
    /// The text in a box was changed by the user.
    Typed(HWND),
    /// A text box got or lost the focus.
    Focus(HWND, bool),
    /// Enter, Esc, or an arrow key in a text box. Answer `true` when it is taken care of.
    EditKey(HWND, u16),
    /// A click on a text box that does not have the focus yet, and a right click on one.
    EditClick(HWND),
    EditMenu(HWND),
    /// A click outside the window that has captured the mouse.
    Outside(HWND),
    Timer(HWND, usize),
    /// Sent with `PostMessageW`.
    Posted(HWND, u32, usize, isize),
    Close(HWND),
    /// The window left full screen, for whatever reason.
    FullEnd,
    /// The main window is gone.
    Gone,
}

pub type Proc = fn(Event) -> bool;

pub(crate) struct Win {
    pub id: isize,
    pub parent: isize,
    pub window: Retained<NSWindow>,
    pub view: Retained<NSView>,
    pub field: Option<Retained<Field>>,
    /// Kept alive here: a window does not own its delegate.
    _watch: Option<Retained<Watch>>,
}

thread_local! {
    pub(crate) static WINS: RefCell<HashMap<isize, Rc<Win>>> = RefCell::default();
    static NEXT: Cell<isize> = const { Cell::new(1) };
    static PROC: Cell<Option<Proc>> = const { Cell::new(None) };
    static TIMERS: RefCell<HashMap<(isize, usize), Retained<NSTimer>>> = RefCell::default();
    pub(crate) static CAPTURE: Cell<isize> = const { Cell::new(0) };
    /// Text color of the boxes.
    static INK: Cell<u32> = const { Cell::new(0) };
    /// The window before it went to full screen.
    pub(crate) static NORMAL: Cell<Option<RECT>> = const { Cell::new(None) };
    static WHEEL: Cell<f64> = const { Cell::new(0.0) };
    /// Smallest size of the main window in points.
    static LEAST: Cell<(f64, f64)> = const { Cell::new((480.0, 360.0)) };
    /// Center of the window buttons, in points from the top; 0 = where macOS puts them.
    static LIGHTS: Cell<f64> = const { Cell::new(0.0) };
}

/// The main window is always the first one made.
pub const MAIN: isize = 1;

pub fn mtm() -> MainThreadMarker {
    MainThreadMarker::new().expect("main thread")
}

pub fn hwnd(id: isize) -> HWND {
    HWND(id as *mut c_void)
}

pub(crate) fn win(h: HWND) -> Option<Rc<Win>> {
    WINS.with_borrow(|w| w.get(&(h.0 as isize)).cloned())
}

pub fn tell(e: Event) -> bool {
    PROC.get().is_some_and(|p| p(e))
}

pub fn listen(p: Proc) {
    PROC.set(Some(p));
}

/// Pixels per point on the screen of the main window.
pub fn scale() -> f64 {
    WINS.with_borrow(|w| w.get(&MAIN).map(|w| w.window.backingScaleFactor())).or_else(|| NSScreen::mainScreen(mtm()).map(|s| s.backingScaleFactor())).unwrap_or(2.0)
}

/// Height of the screen that macOS measures all positions from.
fn floor() -> f64 {
    NSScreen::screens(mtm()).firstObject().map_or(0.0, |s| s.frame().size.height)
}

fn px(v: f64) -> i32 {
    v.round() as i32
}

pub(crate) fn screen_point(p: NSPoint) -> POINT {
    let k = scale();
    POINT { x: px(p.x * k), y: px((floor() - p.y) * k) }
}

/// Pixels in a point for the place of a window that is kept: always the same, whichever screen the window is on, now
/// and at the next start.
pub const KEPT: f64 = 2.0;

pub(crate) fn screen_rect(r: NSRect) -> RECT {
    rect_at(r, scale())
}

pub(crate) fn rect_at(r: NSRect, k: f64) -> RECT {
    let (left, top) = (px(r.origin.x * k), px((floor() - r.origin.y - r.size.height) * k));
    RECT { left, top, right: left + px(r.size.width * k), bottom: top + px(r.size.height * k) }
}

pub(crate) fn from_screen(r: &RECT) -> NSRect {
    frame_at(r, scale())
}

pub(crate) fn frame_at(r: &RECT, k: f64) -> NSRect {
    let (w, h) = ((r.right - r.left) as f64 / k, (r.bottom - r.top) as f64 / k);
    NSRect::new(NSPoint::new(r.left as f64 / k, floor() - r.top as f64 / k - h), NSSize::new(w, h))
}

/// The same from a point on the screen, in points, to pixels inside a window.
pub(crate) fn inside(w: &Win, p: POINT) -> POINT {
    let k = scale();
    let at = w.window.convertPointFromScreen(NSPoint::new(p.x as f64 / k, floor() - p.y as f64 / k));
    let at = w.view.convertPoint_fromView(at, None);
    POINT { x: px(at.x * k), y: px(at.y * k) }
}

pub(crate) fn outside(w: &Win, p: POINT) -> POINT {
    let k = scale();
    let at = w.view.convertPoint_toView(NSPoint::new(p.x as f64 / k, p.y as f64 / k), None);
    screen_point(w.window.convertPointToScreen(at))
}

pub(crate) fn part(r: &RECT) -> NSRect {
    let k = scale();
    NSRect::new(NSPoint::new(r.left as f64 / k, r.top as f64 / k), NSSize::new(((r.right - r.left) as f64 / k).max(0.0), ((r.bottom - r.top) as f64 / k).max(0.0)))
}

fn color(rgb: u32) -> Retained<NSColor> {
    let f = |s: u32| (rgb >> s & 255) as f64 / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(f(16), f(8), f(0), 1.0)
}

// ---- content view ----

define_class!(
    // SAFETY: the overridden methods keep the contract of NSView, and there is no Drop.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumView"]
    #[ivars = Cell<isize>]
    pub struct View;

    unsafe impl NSObjectProtocol for View {}

    impl View {
        #[unsafe(method(isFlipped))]
        fn flipped(&self) -> bool {
            true
        }
        #[unsafe(method(acceptsFirstResponder))]
        fn first(&self) -> bool {
            true
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        // The window is dragged by `drag`, and only from the empty part of the tab bar.
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn moves(&self) -> bool {
            false
        }
        #[unsafe(method(drawRect:))]
        fn draw(&self, _r: NSRect) {
            let Some(g) = NSGraphicsContext::currentContext() else { return };
            let c = g.CGContext();
            let k = 1.0 / scale();
            CGContext::save_g_state(Some(&c));
            CGContext::scale_ctm(Some(&c), k, k);
            tell(Event::Paint(self.hwnd(), HDC(&*c as *const CGContext as *mut c_void)));
            CGContext::restore_g_state(Some(&c));
            if self.ivars().get() == MAIN {
                lights();
            }
        }
        #[unsafe(method(updateTrackingAreas))]
        fn tracking(&self) {
            for a in self.trackingAreas() {
                self.removeTrackingArea(&a);
            }
            let how = NSTrackingAreaOptions::MouseEnteredAndExited | NSTrackingAreaOptions::MouseMoved | NSTrackingAreaOptions::ActiveInKeyWindow | NSTrackingAreaOptions::InVisibleRect;
            // SAFETY: the view outlives its tracking areas.
            let a = unsafe { NSTrackingArea::initWithRect_options_owner_userInfo(objc2::AnyThread::alloc(), self.bounds(), how, Some(self), None) };
            self.addTrackingArea(&a);
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
        }
        #[unsafe(method(mouseDown:))]
        fn down(&self, e: &NSEvent) {
            let right = e.modifierFlags().contains(NSEventModifierFlags::Control);
            self.press(e, if right { 2 } else { 0 });
        }
        #[unsafe(method(rightMouseDown:))]
        fn right_down(&self, e: &NSEvent) {
            self.press(e, 2);
        }
        #[unsafe(method(otherMouseDown:))]
        fn other_down(&self, e: &NSEvent) {
            if e.buttonNumber() == 2 {
                self.press(e, 1);
            }
        }
        #[unsafe(method(otherMouseUp:))]
        fn other_up(&self, e: &NSEvent) {
            if e.buttonNumber() > 2 {
                tell(Event::Side(e.buttonNumber() == 3));
            }
        }
        #[unsafe(method(mouseUp:))]
        fn up(&self, e: &NSEvent) {
            let p = self.at(e);
            tell(Event::Up(self.hwnd(), p.x, p.y));
        }
        #[unsafe(method(mouseMoved:))]
        fn moved(&self, e: &NSEvent) {
            self.glide(e, false);
        }
        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, e: &NSEvent) {
            self.glide(e, true);
        }
        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _e: &NSEvent) {}
        #[unsafe(method(mouseExited:))]
        fn exited(&self, _e: &NSEvent) {
            tell(Event::Leave(self.hwnd()));
        }
        #[unsafe(method(scrollWheel:))]
        fn wheel(&self, e: &NSEvent) {
            // One notch scrolls 90 points; a trackpad moves the page exactly as far as the fingers.
            let d = if e.hasPreciseScrollingDeltas() { e.scrollingDeltaY() * 120.0 / 90.0 } else { e.scrollingDeltaY() * 40.0 };
            let all = WHEEL.get() + d;
            WHEEL.set(all.fract());
            if all.trunc() != 0.0 {
                tell(Event::Wheel(all.trunc() as i32));
            }
        }
        // Without this, macOS beeps for every key that is not used.
        #[unsafe(method(keyDown:))]
        fn key(&self, e: &NSEvent) {
            tell(Event::Key(self.hwnd(), keyboard::from_event(e).0));
        }
        #[unsafe(method(viewDidChangeBackingProperties))]
        fn backing(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidChangeBackingProperties] };
            if self.ivars().get() == MAIN {
                tell(Event::Dpi(dpi()));
            }
        }
    }
);

impl View {
    fn new(frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(Cell::new(0));
        // SAFETY: the designated initializer of NSView.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
    fn hwnd(&self) -> HWND {
        hwnd(self.ivars().get())
    }
    fn at(&self, e: &NSEvent) -> POINT {
        let p = self.convertPoint_fromView(e.locationInWindow(), None);
        let k = scale();
        POINT { x: (p.x * k).floor() as i32, y: (p.y * k).floor() as i32 }
    }
    fn press(&self, e: &NSEvent, button: u8) {
        let p = self.at(e);
        tell(Event::Down(self.hwnd(), p.x, p.y, button, e.clickCount()));
    }
    fn glide(&self, e: &NSEvent, left: bool) {
        let p = self.at(e);
        tell(Event::Move(self.hwnd(), p.x, p.y, left));
    }
}

/// A rectangle of a view, from pixels to points.
pub(crate) fn points(r: &RECT) -> NSRect {
    let k = scale();
    NSRect::new(NSPoint::new(r.left as f64 / k, r.top as f64 / k), NSSize::new((r.right - r.left) as f64 / k, (r.bottom - r.top) as f64 / k))
}

/// What a context lets through, in its own units: pixels while a view paints.
pub(crate) fn clip(dc: HDC) -> RECT {
    // SAFETY: a context of this program that is being painted on, or none.
    let Some(c) = (unsafe { (dc.0 as *const CGContext).as_ref() }) else { return RECT { left: 0, top: 0, right: i32::MAX, bottom: i32::MAX } };
    let b = CGContext::clip_bounding_box(Some(c));
    let (x, y) = (b.origin.x, b.origin.y);
    RECT { left: x.floor() as i32, top: y.floor() as i32, right: (x + b.size.width).ceil() as i32, bottom: (y + b.size.height).ceil() as i32 }
}

pub fn dpi() -> u32 {
    (96.0 * scale()).round() as u32
}

// ---- windows ----

define_class!(
    // SAFETY: only answers whether the panel may take the keyboard.
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumPanel"]
    #[ivars = Cell<bool>]
    pub struct Panel;

    impl Panel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn key(&self) -> bool {
            self.ivars().get()
        }
        #[unsafe(method(canBecomeMainWindow))]
        fn main(&self) -> bool {
            false
        }
    }
);

define_class!(
    // SAFETY: a plain object that receives the notifications of its window and its text boxes.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumWatch"]
    #[ivars = isize]
    pub struct Watch;

    unsafe impl NSObjectProtocol for Watch {}

    unsafe impl NSWindowDelegate for Watch {
        #[unsafe(method(windowDidResize:))]
        fn resized(&self, _n: &NSNotification) {
            if *self.ivars() == MAIN {
                lights();
                tell(Event::Size(false));
            }
        }
        #[unsafe(method(windowDidMove:))]
        fn moved(&self, _n: &NSNotification) {
            if *self.ivars() == MAIN {
                tell(Event::Moved);
            }
        }
        #[unsafe(method(windowDidMiniaturize:))]
        fn hidden(&self, _n: &NSNotification) {
            tell(Event::Size(true));
        }
        #[unsafe(method(windowDidDeminiaturize:))]
        fn back(&self, _n: &NSNotification) {
            tell(Event::Size(false));
        }
        #[unsafe(method(windowDidBecomeKey:))]
        fn key(&self, _n: &NSNotification) {
            tell(Event::Active(hwnd(*self.ivars()), true));
        }
        #[unsafe(method(windowDidResignKey:))]
        fn unkey(&self, _n: &NSNotification) {
            tell(Event::Active(hwnd(*self.ivars()), false));
        }
        #[unsafe(method(windowShouldClose:))]
        fn close(&self, _w: &NSWindow) -> bool {
            tell(Event::Close(hwnd(*self.ivars())));
            false
        }
        #[unsafe(method(windowWillEnterFullScreen:))]
        fn full(&self, _n: &NSNotification) {
            NORMAL.set(win(hwnd(*self.ivars())).map(|w| rect_at(w.window.frame(), KEPT)));
        }
        #[unsafe(method(windowDidExitFullScreen:))]
        fn unfull(&self, _n: &NSNotification) {
            NORMAL.set(None);
            lights();
            tell(Event::FullEnd);
        }
    }
);

impl Watch {
    fn new(id: isize) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(id);
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
}

fn enlist(parent: isize, window: Retained<NSWindow>, view: Retained<NSView>, field: Option<Retained<Field>>, watch: Option<Retained<Watch>>, id: isize) -> HWND {
    WINS.with_borrow_mut(|w| w.insert(id, Rc::new(Win { id, parent, window, view, field, _watch: watch })));
    hwnd(id)
}

fn next() -> isize {
    NEXT.replace(NEXT.get() + 1)
}

/// The main window: its content reaches up to the top edge, with the window buttons of macOS on top of it.
pub fn main_window(w: f64, h: f64) -> HWND {
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable | NSWindowStyleMask::FullSizeContentView;
    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h));
    // SAFETY: the designated initializer; the window is kept alive by `WINS` and must not free itself.
    let win = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm()), frame, style, NSBackingStoreType::Buffered, false) };
    unsafe { win.setReleasedWhenClosed(false) };
    win.setTitlebarAppearsTransparent(true);
    win.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    win.setTabbingMode(NSWindowTabbingMode::Disallowed);
    // Everything is painted in sRGB, so the window takes it over without converting every frame.
    win.setColorSpace(Some(&NSColorSpace::sRGBColorSpace()));
    win.center();
    let id = next();
    let view = View::new(frame);
    view.ivars().set(id);
    view.setWantsLayer(true);
    win.setContentView(Some(&view));
    let watch = Watch::new(id);
    win.setDelegate(Some(ProtocolObject::from_ref(&*watch)));
    win.makeFirstResponder(Some(&view));
    keep_watch();
    enlist(0, win, view.into_super(), None, Some(watch), id)
}

/// A window without a frame above its parent. `keys`: it may take the keyboard.
pub(crate) fn panel(parent: HWND, frame: &RECT, keys: bool) -> HWND {
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let this = Panel::alloc(mtm()).set_ivars(Cell::new(keys));
    // SAFETY: as in `main_window`.
    let win: Retained<Panel> = unsafe {
        msg_send![super(this), initWithContentRect: from_screen(frame), styleMask: style, backing: NSBackingStoreType::Buffered, defer: true]
    };
    unsafe { win.setReleasedWhenClosed(false) };
    win.setOpaque(false);
    win.setBackgroundColor(Some(&NSColor::clearColor()));
    win.setHasShadow(true);
    win.setHidesOnDeactivate(false);
    win.setAnimationBehavior(NSWindowAnimationBehavior::None);
    win.setCollectionBehavior(NSWindowCollectionBehavior::FullScreenAuxiliary);
    win.setColorSpace(Some(&NSColorSpace::sRGBColorSpace()));
    let id = next();
    let view = View::new(NSRect::new(NSPoint::new(0.0, 0.0), win.frame().size));
    view.ivars().set(id);
    view.setWantsLayer(true);
    if let Some(l) = view.layer() {
        // SAFETY: plain properties of CALayer, reached without its own bindings.
        unsafe {
            let _: () = msg_send![&*l, setCornerRadius: 10.0f64];
            let _: () = msg_send![&*l, setMasksToBounds: true];
        }
    }
    win.setContentView(Some(&view));
    let watch = Watch::new(id);
    win.setDelegate(Some(ProtocolObject::from_ref(&*watch)));
    enlist(parent.0 as isize, win.into_super().into_super(), view.into_super(), None, Some(watch), id)
}

pub(crate) fn show(w: &Win, on: bool) {
    if w.field.is_some() {
        if !on && focus() == hwnd(w.id) {
            w.window.makeFirstResponder(Some(&w.view));
        }
        if let Some(f) = &w.field {
            f.setHidden(!on);
        }
        return;
    }
    let above = win(hwnd(w.parent));
    match (above, on) {
        (Some(p), true) if !w.window.isVisible() => unsafe { p.window.addChildWindow_ordered(&w.window, NSWindowOrderingMode::Above) },
        (Some(p), false) => {
            p.window.removeChildWindow(&w.window);
            w.window.orderOut(None);
        }
        (None, true) => w.window.makeKeyAndOrderFront(None),
        (None, false) => w.window.orderOut(None),
        _ => {}
    }
}

pub(crate) fn destroy(h: HWND) {
    let Some(w) = WINS.with_borrow_mut(|w| w.remove(&(h.0 as isize))) else { return };
    TIMERS.with_borrow_mut(|t| t.retain(|k, t| k.0 != w.id || { t.invalidate(); false }));
    if CAPTURE.get() == w.id {
        CAPTURE.set(0);
    }
    if let Some(f) = &w.field {
        f.removeFromSuperview();
        return;
    }
    w.window.setDelegate(None);
    if let Some(p) = win(hwnd(w.parent)) {
        p.window.removeChildWindow(&w.window);
    }
    w.window.orderOut(None);
    if w.id == MAIN {
        tell(Event::Gone);
    }
}

/// Put the window buttons on the middle line of the tab bar.
fn lights() {
    let (Some(w), y) = (win(hwnd(MAIN)), LIGHTS.get()) else { return };
    if y <= 0.0 || w.window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }
    let all = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton].map(|b| w.window.standardWindowButton(b));
    let [Some(a), Some(b), Some(c)] = all else { return };
    // The buttons sit in the title bar, and that in a container that decides how tall it is.
    let Some(bar) = (unsafe { a.superview().and_then(|v| v.superview()) }) else { return };
    let (size, whole) = (a.frame().size, w.window.frame().size.height);
    let tall = y * 2.0;
    let mut f = bar.frame();
    if (f.size.height - tall).abs() > 0.1 || (f.origin.y - (whole - tall)).abs() > 0.1 {
        (f.size.height, f.origin.y) = (tall, whole - tall);
        bar.setFrame(f);
    }
    for (i, b) in [a, b, c].iter().enumerate() {
        let to = NSPoint::new(14.0 + 20.0 * i as f64, (tall - size.height) / 2.0);
        if b.frame().origin != to {
            b.setFrameOrigin(to);
        }
    }
}

pub fn set_lights(y: f64) {
    LIGHTS.set(y);
    lights();
}

pub fn set_least(w: f64, h: f64) {
    if LEAST.replace((w, h)) != (w, h) || w > 0.0 {
        if let Some(m) = win(hwnd(MAIN)) {
            m.window.setContentMinSize(NSSize::new(w, h));
        }
    }
}

/// Dark or light window parts, and the color behind everything.
pub fn frame_look(dark: bool, back: u32) {
    let name = unsafe { if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
    let look = NSAppearance::appearanceNamed(name);
    let all: Vec<_> = WINS.with_borrow(|w| w.values().filter(|w| w.field.is_none()).cloned().collect());
    for w in all {
        w.window.setAppearance(look.as_deref());
        if w.id == MAIN {
            w.window.setBackgroundColor(Some(&color(back)));
        }
    }
}

pub fn dark_mode() -> bool {
    NSUserDefaults::standardUserDefaults().stringForKey(&NSString::from_str("AppleInterfaceStyle")).is_some_and(|s| s.to_string() == "Dark")
}

/// Let the user move the window with the mouse button that is down now.
pub fn drag() {
    if let (Some(w), Some(e)) = (win(hwnd(MAIN)), NSApplication::sharedApplication(mtm()).currentEvent()) {
        w.window.performWindowDragWithEvent(&e);
    }
}

/// A double click on the title bar does what the user chose in System Settings.
pub fn title_double() {
    let Some(w) = win(hwnd(MAIN)) else { return };
    let how = NSUserDefaults::standardUserDefaults().stringForKey(&NSString::from_str("AppleActionOnDoubleClick")).map(|s| s.to_string());
    match how.as_deref() {
        Some("Minimize") => w.window.performMiniaturize(None),
        Some("None") => {}
        _ => w.window.performZoom(None),
    }
}

pub fn is_full() -> bool {
    win(hwnd(MAIN)).is_some_and(|w| w.window.styleMask().contains(NSWindowStyleMask::FullScreen))
}

pub fn set_full(on: bool) {
    if let Some(w) = win(hwnd(MAIN)).filter(|_| on != is_full()) {
        w.window.toggleFullScreen(None);
    }
}

/// The content view of a window, for the views of the web engine, and the window itself.
pub fn place(h: HWND) -> Option<(Retained<NSView>, Retained<NSWindow>)> {
    win(h).map(|w| (w.view.clone(), w.window.clone()))
}

/// Pixels inside a window as a frame for one of its views.
pub fn frame_of(r: &RECT) -> NSRect {
    part(r)
}

// ---- text boxes ----

define_class!(
    // SAFETY: reports when it gets the focus, and otherwise behaves like NSTextField.
    #[unsafe(super(NSTextField))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumField"]
    #[ivars = Cell<isize>]
    pub struct Field;

    unsafe impl NSObjectProtocol for Field {}
    unsafe impl NSControlTextEditingDelegate for Field {
        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn command(&self, _c: &NSControl, _t: &NSTextView, what: Sel) -> bool {
            let keys: [(Sel, VIRTUAL_KEY); 5] =
                [(sel!(insertNewline:), VK_RETURN), (sel!(cancelOperation:), VK_ESCAPE), (sel!(moveDown:), VK_DOWN), (sel!(moveUp:), VK_UP), (sel!(insertLineBreak:), VK_RETURN)];
            keys.iter().find(|k| k.0 == what).is_some_and(|k| tell(Event::EditKey(hwnd(self.ivars().get()), k.1 .0)))
        }
    }
    unsafe impl NSTextFieldDelegate for Field {}

    impl Field {
        #[unsafe(method(controlTextDidChange:))]
        fn typed(&self, _n: &NSNotification) {
            tell(Event::Typed(hwnd(self.ivars().get())));
        }
        #[unsafe(method(controlTextDidEndEditing:))]
        fn ended(&self, _n: &NSNotification) {
            tell(Event::Focus(hwnd(self.ivars().get()), false));
        }
        #[unsafe(method(becomeFirstResponder))]
        fn begin(&self) -> bool {
            let ok: bool = unsafe { msg_send![super(self), becomeFirstResponder] };
            if ok {
                tell(Event::Focus(hwnd(self.ivars().get()), true));
            }
            ok
        }
    }
);

pub(crate) fn edit(parent: HWND, frame: &RECT, visible: bool) -> Option<HWND> {
    let p = win(parent)?;
    let this = Field::alloc(mtm()).set_ivars(Cell::new(0));
    // SAFETY: the designated initializer of NSTextField.
    let f: Retained<Field> = unsafe { msg_send![super(this), initWithFrame: part(frame)] };
    f.setBezeled(false);
    f.setBordered(false);
    f.setDrawsBackground(false);
    f.setFocusRingType(NSFocusRingType::None);
    f.setUsesSingleLineMode(true);
    f.setLineBreakMode(NSLineBreakMode::ByClipping);
    f.setTextColor(Some(&color(INK.get())));
    f.setHidden(!visible);
    if let Some(c) = f.cell() {
        c.setScrollable(true);
        c.setSendsActionOnEndEditing(false);
    }
    // SAFETY: the box is its own delegate, so it lives as long as it is asked. AppKit keeps a weak reference.
    unsafe { f.setDelegate(Some(ProtocolObject::from_ref(&*f))) };
    p.view.addSubview(&f);
    let id = next();
    f.ivars().set(id);
    Some(enlist(p.id, p.window.clone(), p.view.clone(), Some(f), None, id))
}

/// Text color of all boxes, now and later.
pub fn set_ink(rgb: u32) {
    INK.set(rgb);
    WINS.with_borrow(|w| w.values().filter_map(|w| w.field.as_ref()).for_each(|f| f.setTextColor(Some(&color(rgb)))));
}

pub(crate) fn editor(f: &Field) -> Option<Retained<NSText>> {
    f.currentEditor()
}

/// The box holds letters that an input method has not finished yet.
pub(crate) fn composing(f: &Field) -> bool {
    editor(f).and_then(|e| e.downcast::<NSTextView>().ok()).is_some_and(|t| NSTextInputClient::hasMarkedText(&*t))
}

/// Which side a box starts on.
pub fn edit_side(h: HWND, right: bool) {
    if let Some(f) = win(h).as_ref().and_then(|w| w.field.as_ref()) {
        f.setAlignment(if right { NSTextAlignment::Right } else { NSTextAlignment::Left });
        f.setBaseWritingDirection(NSWritingDirection::Natural);
    }
}

#[cfg(feature = "uji")]
thread_local! {
    /// The modifiers of the last key or button, which a script does not really hold down.
    static PRESSED: Cell<NSEventModifierFlags> = const { Cell::new(NSEventModifierFlags::empty()) };
}

/// Command, Shift, and the like, as they are held right now.
pub fn modifiers() -> NSEventModifierFlags {
    let now = NSEvent::modifierFlags_class();
    #[cfg(feature = "uji")]
    let now = now | PRESSED.get();
    now
}

/// The window or box of ours that has the keyboard; null for a web page or another program.
pub(crate) fn focus() -> HWND {
    let key = NSApplication::sharedApplication(mtm()).keyWindow();
    // A script operates the window without taking the keyboard from whoever sits at the Mac.
    #[cfg(feature = "uji")]
    let key = key.or_else(|| place(hwnd(MAIN)).map(|p| p.1));
    let Some(key) = key else { return HWND::default() };
    let Some(first) = key.firstResponder() else { return HWND::default() };
    let first: &AnyObject = &first;
    let id = WINS.with_borrow(|w| {
        let own = w.values().find(|w| match &w.field {
            // While a box is being edited, the shared editor of its window has the keyboard.
            Some(f) => editor(f).is_some_and(|e| std::ptr::eq(&*e as *const NSText as *const AnyObject, first)),
            None => w.window == key && std::ptr::eq(&*w.view as *const NSView as *const AnyObject, first),
        });
        own.map(|w| w.id)
    });
    id.map_or(HWND::default(), hwnd)
}

// ---- keyboard and mouse before anyone else, and time ----

fn keep_watch() {
    let mask = NSEventMask::KeyDown | NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown | NSEventMask::OtherMouseDown;
    let f = RcBlock::new(|e: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit passes a live event.
        let ev = unsafe { e.as_ref() };
        if before(ev) { std::ptr::null_mut() } else { e.as_ptr() }
    });
    // SAFETY: the block has the declared shape. The monitor stays for as long as Gennium runs.
    if let Some(m) = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &f) } {
        std::mem::forget(m);
    }
    let f = RcBlock::new(|_: std::ptr::NonNull<NSNotification>| {
        tell(Event::Theme);
    });
    // SAFETY: as above.
    let o = unsafe {
        NSDistributedNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(&NSString::from_str("AppleInterfaceThemeChangedNotification")), None, Some(&NSOperationQueue::mainQueue()), &f,
        )
    };
    std::mem::forget(o);
}

/// True when the event has been dealt with.
fn before(e: &NSEvent) -> bool {
    #[cfg(feature = "uji")]
    PRESSED.set(e.modifierFlags());
    let Some(at) = e.window(mtm()) else { return false };
    let Some(id) = WINS.with_borrow(|w| w.values().find(|w| w.field.is_none() && w.window == at).map(|w| w.id)) else { return false };
    if e.r#type() == NSEventType::KeyDown {
        return tell(Event::Before(focus(), keyboard::from_event(e).0, e));
    }
    let held = CAPTURE.get();
    if held != 0 && held != id {
        tell(Event::Outside(hwnd(held)));
        return true;
    }
    let hit = WINS.with_borrow(|w| {
        w.values().find(|w| w.window == at && w.field.as_ref().is_some_and(|f| !f.isHidden() && f.mouse_inRect(f.convertPoint_fromView(e.locationInWindow(), None), f.bounds()))).map(|w| w.id)
    });
    let Some(h) = hit.map(hwnd) else { return false };
    match e.r#type() {
        NSEventType::RightMouseDown => tell(Event::EditMenu(h)),
        NSEventType::LeftMouseDown if focus() != h => tell(Event::EditClick(h)),
        _ => false,
    }
}

pub(crate) fn timer(id: isize, n: usize, ms: Option<u32>) {
    if let Some(t) = TIMERS.with_borrow_mut(|t| t.remove(&(id, n))) {
        t.invalidate();
    }
    let Some(ms) = ms else { return };
    let f = RcBlock::new(move |_: std::ptr::NonNull<NSTimer>| {
        tell(Event::Timer(hwnd(id), n));
    });
    // SAFETY: the block has the declared shape and runs on the main thread.
    let t = unsafe { NSTimer::timerWithTimeInterval_repeats_block(ms as f64 / 1000.0, true, &f) };
    // Also while the window is being resized or a menu is open.
    unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&t, NSRunLoopCommonModes) };
    TIMERS.with_borrow_mut(|l| l.insert((id, n), t));
}

#[repr(C)]
struct Queue(c_void);
extern "C" {
    static _dispatch_main_q: Queue;
    fn dispatch_async_f(q: *const Queue, context: *mut c_void, f: extern "C" fn(*mut c_void));
}

/// Run `f` on the main thread, after what is running there now. May be called from any thread.
pub fn later(f: impl FnOnce() + Send + 'static) {
    extern "C" fn run(c: *mut c_void) {
        // SAFETY: made just below, and run once.
        let f = unsafe { Box::from_raw(c as *mut Box<dyn FnOnce() + Send>) };
        f();
    }
    let f: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(f));
    // SAFETY: the main queue always exists.
    unsafe { dispatch_async_f(&_dispatch_main_q, Box::into_raw(f) as _, run) };
}
