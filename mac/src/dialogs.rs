//! The dialogs of macOS: files and folders, and the questions of websites.
use crate::lang::tr;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadOnly;
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_uniform_type_identifiers::UTType;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use windows::host::mtm;
use windows::Win32::Foundation::HWND;

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

fn types(p: &NSSavePanel, ends: &[&str]) {
    let all: Vec<_> = ends.iter().filter_map(|e| UTType::typeWithFilenameExtension(&ns(e))).collect();
    p.setAllowedContentTypes(&NSArray::from_retained_slice(&all));
}

fn open(title: &str, ends: &[&str], folder: bool) -> Option<PathBuf> {
    let p = NSOpenPanel::openPanel(mtm());
    p.setMessage(Some(&ns(title)));
    p.setCanChooseDirectories(folder);
    p.setCanChooseFiles(!folder);
    p.setCanCreateDirectories(folder);
    if !ends.is_empty() {
        types(&p, ends);
    }
    (p.runModal() == NSModalResponseOK).then(|| p.URL()?.path().map(|p| PathBuf::from(p.to_string()))).flatten()
}

fn save(title: &str, start: &Path) -> Option<PathBuf> {
    let p = NSSavePanel::savePanel(mtm());
    p.setMessage(Some(&ns(title)));
    p.setNameFieldStringValue(&ns(&start.file_name().unwrap_or_default().to_string_lossy()));
    if let Some(d) = start.parent().filter(|d| d.is_dir()) {
        p.setDirectoryURL(Some(&NSURL::fileURLWithPath(&ns(&d.to_string_lossy()))));
    }
    p.setCanCreateDirectories(true);
    p.setExtensionHidden(false);
    (p.runModal() == NSModalResponseOK).then(|| p.URL()?.path().map(|p| PathBuf::from(p.to_string()))).flatten()
}

pub fn pick_image(_: HWND) -> Option<PathBuf> {
    open(tr("Pilih wallpaper"), &["jpg", "jpeg", "png", "bmp", "heic", "webp"], false)
}

pub fn pick_marks(_: HWND) -> Option<PathBuf> {
    open(tr("Impor bookmark"), &["html", "htm"], false)
}

pub fn save_marks_as(_: HWND) -> Option<PathBuf> {
    save(tr("Ekspor bookmark"), Path::new("bookmarks.html"))
}

pub fn pick_crx(_: HWND) -> Option<PathBuf> {
    open(tr("Pilih berkas ekstensi (.crx)"), &["crx"], false)
}

pub fn pick_torrent(_: HWND) -> Option<PathBuf> {
    open("Open a BitTorrent file", &["torrent"], false)
}

pub fn pick_data(_: HWND) -> Option<PathBuf> {
    open(tr("Impor data Gennium"), &["json"], false)
}

pub fn pick_csv(_: HWND) -> Option<PathBuf> {
    open(tr("Impor kata sandi"), &["csv"], false)
}

pub fn pick_folder(_: HWND, title: &str) -> windows::core::Result<Option<PathBuf>> {
    Ok(open(title, &[], true))
}

/// macOS always asks before replacing a file, and its dialog never fails to open.
pub fn save_file_as(_: HWND, start: &Path, _over: bool) -> Result<Option<PathBuf>, ()> {
    Ok(save(tr("Simpan sebagai"), start))
}

/// Show an alert on its window, or by itself when there is none. `true`: the first button.
fn show(a: &NSAlert, over: Option<&NSWindow>, then: impl FnOnce(bool) + 'static) {
    match over.filter(|w| w.isVisible() && w.attachedSheet().is_none()) {
        Some(w) => {
            let then = Cell::new(Some(then));
            let done = RcBlock::new(move |r: NSModalResponse| {
                if let Some(f) = then.take() {
                    f(r == NSAlertFirstButtonReturn);
                }
            });
            a.beginSheetModalForWindow_completionHandler(w, Some(&done));
        }
        None => then(a.runModal() == NSAlertFirstButtonReturn),
    }
}

fn field(y: f64, hint: &str, secret: bool) -> Retained<NSTextField> {
    let r = NSRect::new(NSPoint::new(0.0, y), NSSize::new(260.0, 24.0));
    let f = if secret {
        Retained::into_super(NSSecureTextField::initWithFrame(NSSecureTextField::alloc(mtm()), r))
    } else {
        NSTextField::initWithFrame(NSTextField::alloc(mtm()), r)
    };
    f.setPlaceholderString(Some(&ns(hint)));
    f
}

/// A box for having no more dialogs from this site, from its second one on. The function tells whether it is checked.
fn enough(a: &NSAlert, again: bool) -> impl Fn() -> bool + 'static {
    a.setShowsSuppressionButton(again);
    let b = a.suppressionButton().filter(|_| again);
    if let Some(b) = &b {
        b.setTitle(&ns(tr("Jangan tampilkan dialog lagi dari situs ini")));
    }
    move || b.as_ref().is_some_and(|b| b.state() == NSControlStateValueOn)
}

/// `alert`, `confirm`, and `prompt` of a website. `input`: the text to start with, when it asks for one. `again`: it has
/// shown one before; `then` also hears whether the user wants no more of them.
pub fn page(over: Option<&NSWindow>, host: &str, text: &str, cancel: bool, input: Option<&str>, again: bool, then: impl FnOnce(Option<String>, bool) + 'static) {
    let a = NSAlert::new(mtm());
    a.setMessageText(&ns(if host.is_empty() { crate::look::NAME } else { host }));
    a.setInformativeText(&ns(&text.chars().take(2000).collect::<String>()));
    a.addButtonWithTitle(&ns(tr("Oke")));
    if cancel {
        a.addButtonWithTitle(&ns(tr("Batal")));
    }
    let f = input.map(|t| {
        let f = field(0.0, "", false);
        f.setStringValue(&ns(t));
        a.setAccessoryView(Some(&f));
        a.window().setInitialFirstResponder(Some(&f));
        f
    });
    let enough = enough(&a, again);
    show(&a, over, move |ok| then(ok.then(|| f.map_or(String::new(), |f| f.stringValue().to_string())), enough()));
}

/// Before an address is handed to another program. Enter does not agree: the key may still be meant for the page.
pub fn leave(over: Option<&NSWindow>, site: &str, program: &str, url: &str, then: impl FnOnce(bool) + 'static) {
    let a = NSAlert::new(mtm());
    let text = if site.is_empty() { crate::lang::trf("Buka {}?", &[&program]) } else { crate::lang::trf("{} ingin membuka {}", &[&site, &program]) };
    a.setMessageText(&ns(&text));
    a.setInformativeText(&ns(&url.chars().take(300).collect::<String>()));
    a.addButtonWithTitle(&ns(tr("Buka"))).setKeyEquivalent(ns_string!(""));
    a.addButtonWithTitle(&ns(tr("Batal"))).setKeyEquivalent(ns_string!("\u{1b}"));
    show(&a, over, then);
}

/// A question of Gennium with a named answer and "Cancel".
pub fn question(over: Option<&NSWindow>, text: &str, yes: &str, then: impl FnOnce(bool) + 'static) {
    let a = NSAlert::new(mtm());
    a.setMessageText(&ns(crate::look::NAME));
    a.setInformativeText(&ns(text));
    a.addButtonWithTitle(&ns(tr(yes)));
    a.addButtonWithTitle(&ns(tr("Batal")));
    show(&a, over, then);
}

/// User name and password for a site that asks for them in the old way, through HTTP itself.
pub fn sign_in(over: Option<&NSWindow>, host: &str, again: bool, then: impl FnOnce(Option<(String, String)>, bool) + 'static) {
    let a = NSAlert::new(mtm());
    a.setMessageText(&ns(&crate::lang::trf("Masuk ke {}", &[&host])));
    a.addButtonWithTitle(&ns(tr("Masuk")));
    a.addButtonWithTitle(&ns(tr("Batal")));
    let (user, pass) = (field(32.0, tr("Nama pengguna"), false), field(0.0, tr("Kata sandi"), true));
    let both = NSView::initWithFrame(NSView::alloc(mtm()), NSRect::new(NSPoint::ZERO, NSSize::new(260.0, 56.0)));
    both.addSubview(&user);
    both.addSubview(&pass);
    unsafe { user.setNextKeyView(Some(&pass)) };
    a.setAccessoryView(Some(&both));
    a.window().setInitialFirstResponder(Some(&user));
    let enough = enough(&a, again);
    show(&a, over, move |ok| then(ok.then(|| (user.stringValue().to_string(), pass.stringValue().to_string())), enough()));
}
