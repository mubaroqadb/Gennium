//! Non-activating owned popup. WebView2 consumes mouse motion over its child
//! window, so sample the screen pointer only while Arc is in use.
use super::*;
use std::cell::Cell;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;

thread_local! {
    static OVERLAY_RELEASING_CAPTURE: Cell<bool> = const { Cell::new(false) };
}

const TIMER: usize = 7;
const IDLE: u32 = 16;
const FRAME: u32 = 16;

#[derive(Default)]
pub(super) struct Corner {
    window: Option<HWND>,
    interval: u32,
    alpha: u8,
    hot: Option<u8>,
    down: Option<u8>,
    bounds: RECT,
}

impl App {
    pub(in crate::app) fn arc_overlay_edit_attached(&self) -> bool {
        self.arc
            .overlay
            .is_some_and(|win| unsafe { GetParent(self.edit).ok() == Some(win) })
    }

    pub(in crate::app) fn arc_overlay_invalidate(&self) {
        if let Some(win) = self.arc.overlay {
            unsafe {
                let _ = InvalidateRect(Some(win), None, false);
            }
        }
    }

    fn arc_overlay_reparent(&mut self, parent: HWND) {
        let current = unsafe { GetParent(self.edit).ok() };
        if current == Some(parent) {
            return;
        }
        let focused = unsafe { GetFocus() } == self.edit;
        let mut selection = [0u32; 2];
        if focused {
            unsafe {
                let _ = SendMessageW(
                    self.edit,
                    0x00B0,
                    Some(WPARAM((&mut selection[0] as *mut u32) as usize)),
                    Some(LPARAM((&mut selection[1] as *mut u32) as isize)),
                );
            }
        }
        unsafe {
            let _ = SetParent(self.edit, Some(parent));
        }
        if focused {
            unsafe {
                let _ = SetFocus(Some(self.edit));
                let _ = SendMessageW(
                    self.edit,
                    0x00B1,
                    Some(WPARAM(selection[0] as usize)),
                    Some(LPARAM(selection[1] as isize)),
                );
            }
        }
        unsafe {
            let _ = InvalidateRect(Some(self.edit), None, false);
            let _ = UpdateWindow(self.edit);
        }
    }

    fn arc_overlay_edit(&mut self, parent: HWND, visible: bool) {
        let current = unsafe { GetParent(self.edit).ok() };
        if visible {
            self.arc_overlay_reparent(parent);
            if current != Some(parent) || !unsafe { IsWindowVisible(self.edit).as_bool() } {
                unsafe {
                    let _ = ShowWindow(self.edit, SW_SHOWNA);
                }
            }
        } else {
            if self.arc.overlay.is_some_and(|win| current == Some(win)) {
                self.arc_overlay_reparent(self.hwnd);
            }
            if unsafe { IsWindowVisible(self.edit).as_bool() } {
                unsafe {
                    let _ = ShowWindow(self.edit, SW_HIDE);
                }
            }
        }
    }

    pub(in crate::app) fn arc_overlay_update(&mut self) {
        if !self.set.arc.enabled || !self.set.arc.hidden {
            if let Some(win) = self.arc.overlay {
                if unsafe { GetParent(self.edit).ok() } == Some(win) {
                    self.arc_overlay_reparent(self.hwnd);
                }
            }
            if let Some(win) = self.arc.overlay {
                unsafe {
                    let _ = ShowWindow(win, SW_HIDE);
                }
            }
            return;
        }
        if self.arc.preview.frame == 0 {
            if let Some(win) = self.arc.overlay {
                unsafe {
                    let _ = ShowWindow(win, SW_HIDE);
                }
            }
            return;
        }
        let (mut client, mut origin) = (RECT::default(), POINT::default());
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut client);
            let _ = ClientToScreen(self.hwnd, &mut origin);
        }
        let (w, h) = (client.right, client.bottom);
        let visible = self.arc_width(w).clamp(0, w);
        if visible == 0 || h <= 0 {
            if let Some(win) = self.arc.overlay {
                unsafe {
                    let _ = ShowWindow(win, SW_HIDE);
                }
            }
            return;
        }
        let left = side_x(self.arc_x(w), visible, w).clamp(0, w - visible);
        let top = self.chrome_h().clamp(0, h);
        let region_bounds = (left, top, left + visible, h);
        let slide = self.arc.preview.offset(self.s(10));
        let screen_x = origin.x + if self.arc_trailing() { -slide } else { slide };
        let screen_bounds = (screen_x, origin.y, w, h);
        let (win, created) = match self.arc.overlay {
            Some(win) if unsafe { IsWindow(Some(win)).as_bool() } => (win, false),
            _ => {
                let name = w!("GenniumArcWindowActions");
                let instance =
                    HINSTANCE(unsafe { GetWindowLongPtrW(self.hwnd, GWLP_HINSTANCE) as _ });
                unsafe {
                    RegisterClassW(&WNDCLASSW {
                        lpszClassName: name,
                        lpfnWndProc: Some(proc),
                        hInstance: instance,
                        hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                        ..Default::default()
                    });
                }
                let Ok(win) = (unsafe {
                    CreateWindowExW(
                        WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                        name,
                        None,
                        WS_POPUP,
                        0,
                        0,
                        0,
                        0,
                        Some(self.hwnd),
                        None,
                        Some(instance),
                        None,
                    )
                }) else {
                    return;
                };
                self.arc.overlay = Some(win);
                (win, true)
            }
        };
        let was_visible = unsafe { IsWindowVisible(win).as_bool() };
        let region_changed = self.arc.overlay_region != region_bounds;
        let screen_changed = self.arc.overlay_screen != screen_bounds;
        if region_changed {
            let region = unsafe { CreateRectRgn(left, top, left + visible, h) };
            if unsafe { SetWindowRgn(win, Some(region), false) } == 0 {
                unsafe {
                    let _ = DeleteObject(region.into());
                }
            } else {
                self.arc.overlay_region = region_bounds;
            }
        }
        if created || screen_changed {
            let positioned = unsafe {
                SetWindowPos(
                    win,
                    Some(HWND_TOP),
                    screen_x,
                    origin.y,
                    w,
                    h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )
            };
            if positioned.is_ok() {
                self.arc.overlay_screen = screen_bounds;
            }
        } else if !was_visible {
            let _ = unsafe { ShowWindow(win, SW_SHOWNOACTIVATE) };
        }
        self.arc_overlay_edit(win, true);
        if region_changed {
            let _ = unsafe { InvalidateRect(Some(self.edit), None, false) };
        }
        if region_changed || screen_changed || created || !was_visible {
            let _ = unsafe {
                InvalidateRect(Some(win), Some(&rect(left, top, visible, h - top)), false)
            };
        }
    }

    fn arc_overlay_paint(&mut self, win: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let dc = unsafe { BeginPaint(win, &mut ps) };
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(win, &mut r) };
        // The overlay paints independently from the owner window. Refresh its
        // own hit targets here so hover and clicks never wait for a main-window
        // paint to catch up.
        let visible = self.arc_width(r.right);
        let left = self.arc_x(r.right);
        let top = self.chrome_h();
        self.hits.retain(|(hit, _)| {
            hit.right <= left
                || hit.left >= left + visible
                || hit.bottom <= top
                || hit.top >= r.bottom
        });
        self.paint_arc(dc, r, self.chrome_h());
        let _ = unsafe { EndPaint(win, &ps) };
    }

    pub(in crate::app) fn arc_corner_timer(&mut self) {
        let active =
            self.set.arc.enabled && !self.minimized && !self.full() && self.intro.is_none();
        if !active {
            if self.arc.corner.interval != 0 {
                self.corner_interval(0);
                if let Some(win) = self.arc.corner.window.take() {
                    unsafe {
                        let _ = DestroyWindow(win);
                    }
                }
                if let Some(win) = self.arc.overlay.take() {
                    self.arc_overlay_edit(self.hwnd, false);
                    unsafe {
                        let _ = DestroyWindow(win);
                    }
                }
                self.arc.corner = Corner::default();
                self.arc.preview = Preview::default();
            }
        } else if self.arc.corner.interval == 0 {
            self.corner_interval(IDLE);
        }
    }
    fn corner_interval(&mut self, ms: u32) {
        if self.arc.corner.interval == ms {
            return;
        }
        unsafe {
            if ms == 0 {
                let _ = KillTimer(Some(self.hwnd), TIMER);
            } else {
                SetTimer(Some(self.hwnd), TIMER, ms, Some(tick));
            }
        }
        self.arc.corner.interval = ms;
    }
    pub(super) fn corner_buttons(&self) -> impl Iterator<Item = (RECT, u8)> + '_ {
        let count = if self.set.arc.hidden { 4 } else { 3 };
        (0..count).map(move |i| {
            let id = if count == 4 { (i + 3) % 4 } else { i };
            (
                rect(self.s(8 + i * 38), self.s(4), self.s(30), self.s(30)),
                id as u8,
            )
        })
    }
    fn corner_at(&self, x: i32, y: i32) -> Option<u8> {
        self.corner_buttons()
            .find_map(|(r, id)| hit(&r, x, y).then_some(id))
    }
    fn corner_paint(&self, dc: HDC) {
        let state = &self.arc.corner;
        let w = state.bounds.right - state.bounds.left;
        let h = state.bounds.bottom - state.bounds.top;
        if w <= 0 || h <= 0 {
            return;
        }
        let buf = Surface::new(dc, w, h);
        let c = Canvas::new(&buf);
        let k = self.col();
        let area = rect(0, 0, w, h);
        c.fill(&area, k.hover);
        c.round(&inset(&area, self.s(1)), self.s(10), op(k.bar));
        let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        for (r, id) in self.corner_buttons() {
            let hot = state.hot == Some(id);
            if hot {
                let pressed = state.down == Some(id);
                c.round(
                    &inset(&r, self.s(1)),
                    self.s(7),
                    op(if id == 2 {
                        if pressed {
                            lerp(0xe0263c, k.bar, 0.20)
                        } else {
                            0xe0263c
                        }
                    } else if pressed {
                        k.field
                    } else {
                        k.hover
                    }),
                );
            }
            let glyph = match id {
                0 => "\u{E921}",
                1 if zoomed => "\u{E923}",
                1 => "\u{E922}",
                2 => "\u{E8BB}",
                _ => "\u{E90C}",
            };
            c.text(
                glyph,
                &r,
                &self.fonts.tiny,
                if hot && id == 2 { 0xffffff } else { k.text },
                CENTER,
            );
        }
        buf.copy_to(dc, 0, 0);
    }
    unsafe fn corner_tick(&mut self) {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return;
        }
        let mut origin = POINT::default();
        let _ = ClientToScreen(self.hwnd, &mut origin);
        let right = origin.x + self.client_w();
        let width = self.s(if self.set.arc.hidden { 160 } else { 122 });
        let bounds = rect(
            right - width - self.s(6),
            origin.y + self.s(5),
            width,
            self.s(38),
        );
        let state = &self.arc.corner;
        let over = WindowFromPoint(p);
        let root = GetAncestor(over, GA_ROOT);
        let visible = GetForegroundWindow() == self.hwnd
            && self.pop.is_none()
            && !self.newtab_dialog
            && self.pressed.is_none()
            && (root == self.hwnd
                || self.arc.overlay.is_some_and(|win| root == win)
                || Some(over) == state.window
                || Some(over) == self.arc.overlay);
        let active = visible && self.corner_hover(p, origin.y, right, bounds);
        let captured = state.down.is_some();
        // An extension may also have a hidden background WebView. Only an
        // active owned popup should keep a temporary sidebar open.
        let held = self.pop.is_some()
            || (self.ext_pop.is_some()
                && GetWindow(GetForegroundWindow(), GW_OWNER).ok() == Some(self.hwnd))
            || active
            || captured
            || self.newtab_dialog
            || self.pressed.is_some()
            || !self.sugg.is_empty()
            || GetFocus() == self.edit
            || GetFocus() == self.arc_name_edit;
        self.arc_preview_pointer(
            p.x - origin.x,
            p.y - origin.y,
            visible && !active && !captured,
            held,
            Instant::now(),
        );
        if self.set.arc.hidden && self.arc.preview.frame > 0 {
            self.arc_overlay_update();
        }
        self.corner_update(bounds, active || captured);
        self.corner_speed();
    }

    pub(super) fn arc_preview_pointer(
        &mut self,
        x: i32,
        y: i32,
        over: bool,
        held: bool,
        now: Instant,
    ) {
        if !self.set.arc.hidden {
            return;
        }
        let w = self.client_w();
        let full = width(self.set.arc.width, w, self.dpi);
        let pos = side_x(x.clamp(0, (w - 1).max(0)), 1, w);
        let edge_x = if self.set.arc.right { w } else { 0 };
        let old_visible = self.arc.preview.extent(full);
        let distance = if self.set.arc.right {
            edge_x - 1 - pos
        } else {
            pos
        };
        let in_window = over && (-self.s(6)..self.content.bottom + self.s(6)).contains(&y);
        let on_side = in_window && y >= self.chrome_h();
        let edge = in_window && (0..self.s(10)).contains(&distance);
        let inside = edge || on_side && (0..full + self.s(4)).contains(&distance);
        let geometrically_inside = y >= self.chrome_h()
            && y < self.content.bottom + self.s(6)
            && (0..full + self.s(4)).contains(&distance);
        if self.arc.preview.keep_open_under_pointer && !geometrically_inside {
            self.arc.preview.keep_open_under_pointer = false;
        }
        if self.arc.preview.tick(
            now,
            edge,
            inside,
            held || self.arc.preview.keep_open_under_pointer,
        ) {
            self.arc_overlay_update();
            let visible = self.arc_width(w);
            let span = old_visible.max(visible);
            let logical_left = if self.set.arc.right {
                w - span
            } else {
                0
            };
            let left = side_x(logical_left, span, w);
            let _ = unsafe {
                InvalidateRect(
                    Some(self.hwnd),
                    Some(&rect(
                        left,
                        self.chrome_h(),
                        span,
                        self.content.bottom - self.chrome_h(),
                    )),
                    false,
                )
            };
        }
    }

    fn corner_speed(&mut self) {
        let alpha = self.arc.corner.alpha;
        let frame = self.arc.preview.frame;
        self.corner_interval(
            if !matches!(alpha, 0 | 255) || frame > 0 && frame < Preview::FRAMES {
                FRAME
            } else {
                IDLE
            },
        );
    }

    // The expanded hit area bridges the inset from the edge, including on a maximized monitor.
    fn corner_hover(&self, p: POINT, top: i32, right: i32, bounds: RECT) -> bool {
        p.x < right
            && p.y >= top
            && if self.arc.corner.alpha > 0 {
                p.x >= bounds.left - self.s(6) && p.y < bounds.bottom + self.s(6)
            } else {
                p.x >= right - self.s(76) && p.y < top + self.s(10)
            }
    }
    unsafe fn corner_update(&mut self, bounds: RECT, active: bool) {
        let radius = self.s(21);
        let state = &mut self.arc.corner;
        if !active && state.alpha == 0 {
            return;
        }
        let win = match state.window {
            Some(w) => w,
            None => {
                let name = w!("GenniumArcWindowActions");
                let instance = HINSTANCE(GetWindowLongPtrW(self.hwnd, GWLP_HINSTANCE) as _);
                RegisterClassW(&WNDCLASSW {
                    lpszClassName: name,
                    lpfnWndProc: Some(proc),
                    hInstance: instance,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    ..Default::default()
                });
                let Ok(win) = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                    name,
                    None,
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    Some(self.hwnd),
                    None,
                    Some(instance),
                    None,
                ) else {
                    return;
                };
                state.window = Some(win);
                win
            }
        };
        let before = state.alpha;
        state.alpha = if active {
            before.saturating_add(48)
        } else {
            before.saturating_sub(36)
        };
        if before != state.alpha {
            let _ = SetLayeredWindowAttributes(win, COLORREF(0), state.alpha, LWA_ALPHA);
        }
        if state.alpha == 0 {
            state.hot = None;
            let _ = ShowWindow(win, SW_HIDE);
        } else if before == 0 || state.bounds != bounds {
            state.bounds = bounds;
            let (w, h) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
            let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius, radius);
            if SetWindowRgn(win, Some(region), false) == 0 {
                let _ = DeleteObject(region.into());
            }
            let _ = SetWindowPos(
                win,
                Some(HWND_TOP),
                bounds.left,
                bounds.top,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(win), None, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Uses a temporary native browser window"]
    fn arc_native_window_buttons() {
        let dir = std::env::temp_dir().join(format!("gennium-arc-buttons-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("pengaturan.json"),
            r#"{"welcomed":true,"updates":false,"arc":{"enabled":true}}"#,
        )
        .unwrap();
        unsafe {
            let (hwnd, ..) =
                crate::open(dir, false, None, &HSTRING::from("gennium-arc-buttons")).unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            drain();
            APP.with_borrow_mut(|slot| {
                let a = slot.as_mut().unwrap();
                let now = Instant::now();
                let whole = a.client_w();
                let y = a.chrome_h() + a.s(90);
                let pref = a.set.arc.width;
                for right in [false, true] {
                    a.set.arc.right = right;
                    a.arc_toggle();
                    a.sync();
                    let x = if right { whole - 1 } else { 0 };
                    a.arc_preview_pointer(whole - 1 - x, y, true, false, now);
                    assert_eq!(a.arc_width(whole), 0);
                    for _ in 0..Preview::FRAMES {
                        a.arc_preview_pointer(x, y, true, false, now);
                    }
                    let open = a.arc_width(whole);
                    assert!(open > 0 && a.set.arc.hidden);
                    a.arc_preview_pointer(whole / 2, y, true, false, now);
                    a.arc_preview_pointer(
                        whole / 2,
                        y,
                        true,
                        false,
                        now + Duration::from_millis(180),
                    );
                    assert_eq!(a.arc_width(whole), open);
                    a.arc_preview_pointer(
                        whole / 2,
                        y,
                        false,
                        true,
                        now + Duration::from_millis(400),
                    );
                    assert_eq!(a.arc_width(whole), open);
                    a.arc_preview_pointer(
                        whole / 2,
                        y,
                        true,
                        false,
                        now + Duration::from_millis(500),
                    );
                    for _ in 0..Preview::FRAMES {
                        a.arc_preview_pointer(
                            whole / 2,
                            y,
                            true,
                            false,
                            now + Duration::from_millis(800),
                        );
                    }
                    assert_eq!(a.arc_width(whole), 0);
                    for _ in 0..Preview::FRAMES {
                        a.arc_preview_pointer(x, y, true, false, now + Duration::from_secs(1));
                    }
                    a.arc_action(Toggle);
                    a.sync();
                    assert!(
                        !a.set.arc.hidden && a.arc_width(whole) == open && a.set.arc.width == pref
                    );
                    for (r, id) in a.corner_buttons() {
                        assert_eq!(r.right - r.left, r.bottom - r.top);
                        assert_eq!(
                            a.corner_at((r.left + r.right) / 2, (r.top + r.bottom) / 2),
                            Some(id)
                        );
                    }
                }
                let right = a.client_w();
                let bounds = rect(right - a.s(128), a.s(5), a.s(122), a.s(38));
                let corner = POINT { x: right - 1, y: 0 };
                let first = POINT {
                    x: bounds.left + a.s(15),
                    y: a.s(20),
                };
                assert!(!a.corner_hover(first, 0, right, bounds));
                assert!(a.corner_hover(corner, 0, right, bounds));
                a.corner_update(bounds, true);
                assert!((1..255).contains(&a.arc.corner.alpha));
                for p in [
                    POINT {
                        x: right - a.s(4),
                        y: a.s(4),
                    },
                    first,
                ] {
                    assert!(a.corner_hover(p, 0, right, bounds));
                    a.corner_update(bounds, true);
                }
                assert!(!a.corner_hover(
                    POINT {
                        x: right - 1,
                        y: a.s(80)
                    },
                    0,
                    right,
                    bounds
                ));
                for _ in 0..8 {
                    a.corner_update(bounds, false);
                }
                assert_eq!(a.arc.corner.alpha, 0);
                assert!(!IsWindowVisible(a.arc.corner.window.unwrap()).as_bool());
            });
            let click = |id| {
                let (win, param) = APP.with_borrow_mut(|slot| {
                    let a = slot.as_mut().unwrap();
                    let width = a.s(122);
                    let bounds = rect(30, 30, width, a.s(38));
                    for _ in 0..6 {
                        a.corner_update(bounds, true);
                    }
                    let win = a.arc.corner.window.unwrap();
                    assert!(IsWindowVisible(win).as_bool());
                    assert_eq!(a.arc.corner.alpha, 255);
                    let (r, _) = a.corner_buttons().find(|(_, b)| *b == id).unwrap();
                    let x = side_x((r.left + r.right) / 2, 1, width);
                    (win, LPARAM((((r.top + r.bottom) / 2) << 16 | x) as isize))
                });
                for msg in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP] {
                    SendMessageW(win, msg, None, Some(param));
                }
                drain();
            };
            click(1);
            assert!(IsZoomed(hwnd).as_bool());
            click(1);
            assert!(!IsZoomed(hwnd).as_bool());
            click(0);
            assert!(IsIconic(hwnd).as_bool());
            let _ = ShowWindow(hwnd, SW_RESTORE);
            drain();
            click(2);
            assert!(!IsWindow(Some(hwnd)).as_bool());
        }
    }
}

unsafe extern "system" fn tick(hwnd: HWND, _: u32, _: usize, _: u32) {
    APP.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            if let Some(a) = slot
                .as_mut()
                .filter(|a| a.hwnd == hwnd && a.arc.corner.interval > 0)
            {
                a.corner_tick();
            }
        }
    });
}
unsafe extern "system" fn proc(win: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_CTLCOLOREDIT | WM_COMMAND => {
            if let Ok(owner) = GetWindow(win, GW_OWNER) {
                return SendMessageW(owner, msg, Some(wp), Some(lp));
            }
            return DefWindowProcW(win, msg, wp, lp);
        }
        WM_PAINT => {
            let Some(overlay) = APP.with(|slot| {
                slot.try_borrow()
                    .ok()
                    .map(|slot| slot.as_ref().is_some_and(|a| a.arc.overlay == Some(win)))
            }) else {
                // Leave the update region invalid. The normal message loop will
                // retry after the app's current UI update releases its borrow.
                return LRESULT(0);
            };
            if overlay {
                let painted = APP.with(|slot| {
                    let Ok(mut slot) = slot.try_borrow_mut() else {
                        return false;
                    };
                    if let Some(a) = slot.as_mut() {
                        a.arc_overlay_paint(win);
                        true
                    } else {
                        false
                    }
                });
                if !painted {
                    return LRESULT(0);
                }
            } else {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(win, &mut ps);
                APP.with(|slot| {
                    if let Ok(a) = slot.try_borrow() {
                        if let Some(a) = a.as_ref() {
                            a.corner_paint(dc);
                        }
                    }
                });
                let _ = EndPaint(win, &ps);
            }
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP
        | WM_MOUSEWHEEL | WM_CAPTURECHANGED | WM_MOUSELEAVE => {
            let Some(overlay) = APP.with(|slot| {
                slot.try_borrow()
                    .ok()
                    .map(|slot| slot.as_ref().is_some_and(|a| a.arc.overlay == Some(win)))
            }) else {
                return LRESULT(0);
            };
            if overlay {
                let owner = GetWindow(win, GW_OWNER).ok();
                let to_owner = |mut point: POINT| {
                    let _ = ClientToScreen(win, &mut point);
                    if let Some(owner) = owner {
                        let _ = ScreenToClient(owner, &mut point);
                    }
                    point
                };
                if msg == WM_MOUSEMOVE {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: win,
                        ..Default::default()
                    };
                    let _ = TrackMouseEvent(&mut track);
                }
                if matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN) {
                    SetCapture(win);
                }
                if msg == WM_MOUSELEAVE {
                    dispatch_if_idle(Ev::MouseLeave);
                } else if msg == WM_MOUSEMOVE {
                    let (x, y) = crate::at_xy(win, lp);
                    let point = to_owner(POINT { x, y });
                    dispatch_if_idle(Ev::MouseMove(point.x, point.y, wp.0 & 1 != 0));
                } else if msg == WM_LBUTTONDOWN {
                    let (x, y) = crate::at_xy(win, lp);
                    let point = to_owner(POINT { x, y });
                    dispatch_if_idle(Ev::MouseDown(point.x, point.y, 0));
                } else if msg == WM_RBUTTONDOWN {
                    let (x, y) = crate::at_xy(win, lp);
                    let point = to_owner(POINT { x, y });
                    dispatch_if_idle(Ev::MouseDown(point.x, point.y, 2));
                } else if msg == WM_LBUTTONUP {
                    let (x, y) = crate::at_xy(win, lp);
                    let point = to_owner(POINT { x, y });
                    OVERLAY_RELEASING_CAPTURE.with(|releasing| {
                        releasing.set(true);
                        let _ = ReleaseCapture();
                        releasing.set(false);
                    });
                    dispatch_if_idle(Ev::MouseUp(point.x, point.y));
                } else if msg == WM_RBUTTONUP {
                    OVERLAY_RELEASING_CAPTURE.with(|releasing| {
                        releasing.set(true);
                        let _ = ReleaseCapture();
                        releasing.set(false);
                    });
                } else if msg == WM_MOUSEWHEEL {
                    let mut p = POINT {
                        x: (lp.0 & 0xffff) as i16 as i32,
                        y: ((lp.0 >> 16) & 0xffff) as i16 as i32,
                    };
                    if let Some(owner) = owner {
                        let _ = ScreenToClient(owner, &mut p);
                    }
                    dispatch_if_idle(Ev::WheelAt((wp.0 >> 16) as i16 as i32, p.x, p.y));
                } else if msg == WM_CAPTURECHANGED {
                    if !OVERLAY_RELEASING_CAPTURE.with(Cell::get) {
                        dispatch_if_idle(Ev::MouseUp(-1, -1));
                    }
                }
                return LRESULT(0);
            }
            if msg == WM_MOUSEMOVE {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: win,
                    ..Default::default()
                };
                let _ = TrackMouseEvent(&mut track);
            }
            if msg == WM_LBUTTONDOWN {
                SetCapture(win);
            }
            APP.with(|slot| {
                let Ok(mut a) = slot.try_borrow_mut() else {
                    return;
                };
                let Some(a) = a.as_mut() else { return };
                let (x, y) = crate::at_xy(win, lp);
                let hot = if matches!(msg, WM_MOUSELEAVE | WM_CAPTURECHANGED) {
                    None
                } else {
                    a.corner_at(x, y)
                };
                let state = &mut a.arc.corner;
                if state.hot != hot || msg != WM_MOUSEMOVE {
                    let _ = InvalidateRect(Some(win), None, false);
                }
                state.hot = hot;
                match msg {
                    WM_LBUTTONDOWN => state.down = hot,
                    WM_CAPTURECHANGED => state.down = None,
                    WM_LBUTTONUP => {
                        if let Some(i) = state.down.take().filter(|i| Some(*i) == hot) {
                            post(Ev::Arc(if i == 3 { Toggle } else { Window(i) }));
                        }
                    }
                    _ => {}
                }
            });
            if msg == WM_LBUTTONUP {
                let _ = ReleaseCapture();
            }
        }
        _ => return DefWindowProcW(win, msg, wp, lp),
    }
    LRESULT(0)
}
