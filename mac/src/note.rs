//! Notifications from websites and from Gennium, shown by macOS itself. The same functions as `src/note.rs`.
use crate::app::{Ev, WM_NOTE};
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObjectProtocol};
use objc2::{define_class, msg_send, AnyThread};
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[link(name = "UserNotifications", kind = "framework")]
unsafe extern "C" {}

/// Older ones stay in the notification center, but clicking them no longer opens their tab.
const KEEP: usize = 60;

struct Note {
    n: usize,
    tag: String,
    from: From,
}

thread_local! {
    static NOTES: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
    static NEXT: Cell<usize> = const { Cell::new(0) };
    static CENTER: RefCell<Option<(Retained<AnyObject>, Retained<Hear>)>> = const { RefCell::new(None) };
}

/// The user said no in System Settings.
static DENIED: AtomicBool = AtomicBool::new(false);

/// Who made a notification, and so who hears what became of it.
pub enum From {
    /// A page in this tab, with the number it gave the notification.
    Page(u64, crate::engine::Page, String),
    /// Gennium itself, about a downloaded file or anything else.
    Own(Option<PathBuf>),
}

impl From {
    fn tell(&self, what: &str) {
        if let From::Page(_, p, k) = self {
            p.note(k, what);
        }
    }
}

/// Where a click leads.
pub enum Goal {
    Tab(u64),
    File(PathBuf),
    Gennium,
}

/// What is to be shown.
pub struct Message {
    pub from: From,
    pub origin: String,
    pub title: String,
    pub body: String,
    pub tag: String,
    pub silent: bool,
}

define_class!(
    // SAFETY: a plain object that macOS calls on one of its own threads; only the number of a notification crosses over.
    #[unsafe(super(NSObject))]
    #[name = "GenniumNotes"]
    struct Hear;

    unsafe impl NSObjectProtocol for Hear {}

    impl Hear {
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn front(&self, _c: &AnyObject, _n: &AnyObject, go: &DynBlock<dyn Fn(usize)>) {
            go.call((1 << 1 | 1 << 3 | 1 << 4,)); // sound, list, and banner, also while Gennium is in front
        }
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn answered(&self, _c: &AnyObject, r: &AnyObject, go: &DynBlock<dyn Fn()>) {
            // SAFETY: the properties have these types.
            let (id, what): (Retained<NSString>, Retained<NSString>) = unsafe {
                let n: Retained<AnyObject> = msg_send![r, notification];
                let q: Retained<AnyObject> = msg_send![&*n, request];
                (msg_send![&*q, identifier], msg_send![r, actionIdentifier])
            };
            let clicked = !what.to_string().contains("Dismiss");
            if let Some(n) = id.to_string().rsplit('-').next().and_then(|n| n.parse().ok()) {
                let main = HWND(windows::host::MAIN as _);
                let _ = unsafe { PostMessageW(Some(main), WM_NOTE, WPARAM(n), LPARAM(clicked as isize)) };
            }
            go.call(());
        }
    }
);

/// The notification center of macOS. It only exists for programs that run from an application bundle.
fn center() -> Option<Retained<AnyObject>> {
    if let Some(c) = CENTER.with_borrow(|c| c.as_ref().map(|c| c.0.clone())) {
        return Some(c);
    }
    NSBundle::mainBundle().bundleIdentifier()?;
    let class = AnyClass::get(c"UNUserNotificationCenter")?;
    // SAFETY: methods of UNUserNotificationCenter; the delegate is kept in `CENTER`.
    unsafe {
        let c: Retained<AnyObject> = msg_send![class, currentNotificationCenter];
        let hear: Retained<Hear> = msg_send![Hear::alloc(), init];
        let _: () = msg_send![&*c, setDelegate: &*hear];
        let done = RcBlock::new(|ok: objc2::runtime::Bool, _e: *mut NSError| DENIED.store(!ok.as_bool(), Ordering::Relaxed));
        let _: () = msg_send![&*c, requestAuthorizationWithOptions: 1usize << 1 | 1 << 2, completionHandler: &*done];
        CENTER.set(Some((c.clone(), hear)));
        Some(c)
    }
}

/// The user turned notifications off for Gennium in System Settings.
pub fn off(_dir: &Path) -> bool {
    center().is_none() || DENIED.load(Ordering::Relaxed)
}

fn plain(s: &str, max: usize) -> Retained<NSString> {
    NSString::from_str(&s.chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect::<String>())
}

/// The number as macOS sees it. The process belongs to it: another Gennium window may count from one as well.
fn name(n: usize) -> Retained<NSString> {
    NSString::from_str(&format!("gennium-{}-{n}", std::process::id()))
}

/// `icon`: the site's saved logo, if there is one.
pub fn show(_hwnd: HWND, dir: &Path, m: Message, host: &str, icon: Option<&Path>) -> windows::core::Result<()> {
    let c = center().ok_or_else(|| windows::core::Error::new("UserNotifications"))?;
    let class = |n: &std::ffi::CStr| AnyClass::get(n).ok_or_else(|| windows::core::Error::new("UserNotifications"));
    let n = NEXT.get() + 1;
    NEXT.set(n);
    // A message with the same tag from the same site replaces the previous one.
    let tag = if m.tag.is_empty() { String::new() } else { format!("{} {}", m.origin, m.tag) };
    if !tag.is_empty() {
        close(|o| o.tag == tag);
    }
    // SAFETY: classes and properties of the UserNotifications framework with their types.
    unsafe {
        let t: Retained<AnyObject> = msg_send![class(c"UNMutableNotificationContent")?, new];
        let _: () = msg_send![&*t, setTitle: &*plain(&m.title, 200)];
        let _: () = msg_send![&*t, setSubtitle: &*plain(host, 100)];
        let _: () = msg_send![&*t, setBody: &*plain(&m.body, 600)];
        if !m.silent {
            let s: Retained<AnyObject> = msg_send![class(c"UNNotificationSound")?, defaultSound];
            let _: () = msg_send![&*t, setSound: &*s];
        }
        // macOS takes the file away, so it gets a copy.
        let copy = dir.join(format!("notifikasi-{n}.png"));
        if let Some(true) = icon.map(|i| std::fs::copy(i, &copy).is_ok_and(|n| n > 0)) {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&copy.to_string_lossy()));
            let a: Option<Retained<AnyObject>> = msg_send![
                class(c"UNNotificationAttachment")?, attachmentWithIdentifier: ns_string!("logo"), URL: &*url,
                options: std::ptr::null::<AnyObject>(), error: std::ptr::null_mut::<*mut NSError>()
            ];
            match a {
                Some(a) => msg_send![&*t, setAttachments: &*NSArray::from_retained_slice(&[a])],
                None => _ = std::fs::remove_file(&copy),
            }
        }
        let q: Retained<AnyObject> = msg_send![class(c"UNNotificationRequest")?, requestWithIdentifier: &*name(n), content: &*t, trigger: std::ptr::null::<AnyObject>()];
        let _: () = msg_send![&*c, addNotificationRequest: &*q, withCompletionHandler: std::ptr::null::<AnyObject>()];
    }
    m.from.tell("show");
    NOTES.with_borrow_mut(|l| {
        if l.len() >= KEEP {
            l.remove(0);
        }
        l.push(Note { n, tag, from: m.from });
    });
    Ok(())
}

/// Take the matching notifications off the screen.
fn close(which: impl Fn(&Note) -> bool) {
    let gone: Vec<Note> = NOTES.with_borrow_mut(|l| {
        let (gone, stay) = std::mem::take(l).into_iter().partition(|n| which(n));
        *l = stay;
        gone
    });
    if gone.is_empty() {
        return;
    }
    if let Some((c, _)) = CENTER.with_borrow(|c| c.clone()) {
        let names: Vec<_> = gone.iter().map(|g| name(g.n)).collect();
        // SAFETY: an array of texts, as asked for.
        let _: () = unsafe { msg_send![&*c, removeDeliveredNotificationsWithIdentifiers: &*NSArray::from_retained_slice(&names)] };
    }
    gone.iter().for_each(|o| o.from.tell("close"));
}

/// The page itself withdrew this one.
pub fn withdraw(tab: u64, key: &str) {
    close(|n| matches!(&n.from, From::Page(t, _, k) if *t == tab && k == key));
}

/// The answer from macOS, and what to open when the notification was clicked.
pub fn answer(n: usize, clicked: bool) -> Option<Goal> {
    let o = NOTES.with_borrow_mut(|l| l.iter().position(|o| o.n == n).map(|i| l.remove(i)))?;
    o.from.tell(if clicked { "click" } else { "close" });
    clicked.then_some(match o.from {
        From::Page(t, ..) => Goal::Tab(t),
        From::Own(Some(f)) => Goal::File(f),
        From::Own(None) => Goal::Gennium,
    })
}

/// Without Gennium a click would do nothing, so nothing stays behind in the notification center.
pub fn clear() {
    close(|_| true);
}

/// `https://example.com` from a full address.
pub fn origin(url: &str) -> Option<&str> {
    let start = url.find("://")? + 3;
    let end = url[start..].find(['/', '?', '#']).map_or(url.len(), |i| start + i);
    (end > start && url.starts_with("http")).then_some(&url[..end])
}

pub fn from_window(n: usize, clicked: isize) -> Ev {
    Ev::NoteAnswer(n, clicked != 0)
}
