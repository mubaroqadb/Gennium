//! The dialogs of GTK: files and folders, and the questions of websites.
use crate::lang::{tr, trf};
use gtk4::prelude::*;
use gtk4::{self as gtk, gio};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use windows::host::{main_widget, wait};
use windows::Win32::Foundation::HWND;

fn kinds(name: &str, ends: &[&str]) -> gio::ListStore {
    let f = gtk::FileFilter::new();
    f.set_name(Some(name));
    ends.iter().for_each(|e| f.add_suffix(e));
    let l = gio::ListStore::new::<gtk::FileFilter>();
    l.append(&f);
    l
}

fn dialog(title: &str, ends: &[&str]) -> gtk::FileDialog {
    let d = gtk::FileDialog::builder().title(title).modal(true).build();
    if !ends.is_empty() {
        d.set_filters(Some(&kinds(&ends.join(", "), ends)));
    }
    d
}

type Answer = Result<gio::File, gtk::glib::Error>;

fn path(a: Option<Answer>) -> Option<PathBuf> {
    a?.ok()?.path()
}

fn open(title: &str, ends: &[&str]) -> Option<PathBuf> {
    let d = dialog(title, ends);
    path(wait(|done| d.open(main_widget().as_ref(), gio::Cancellable::NONE, done)))
}

fn save(title: &str, start: &Path) -> Option<PathBuf> {
    let end = start.extension().unwrap_or_default().to_string_lossy();
    let ends = [&*end];
    let d = dialog(title, if end.is_empty() { &[] } else { &ends });
    d.set_initial_name(start.file_name().map(|n| n.to_string_lossy()).as_deref());
    if let Some(at) = start.parent().filter(|d| d.is_dir()) {
        d.set_initial_folder(Some(&gio::File::for_path(at)));
    }
    path(wait(|done| d.save(main_widget().as_ref(), gio::Cancellable::NONE, done)))
}

pub fn pick_image(_: HWND) -> Option<PathBuf> {
    open(tr("Pilih wallpaper"), &["jpg", "jpeg", "png", "bmp", "gif", "webp"])
}

pub fn pick_marks(_: HWND) -> Option<PathBuf> {
    open(tr("Impor bookmark"), &["html", "htm"])
}

pub fn save_marks_as(_: HWND) -> Option<PathBuf> {
    save(tr("Ekspor bookmark"), Path::new("bookmarks.html"))
}

pub fn pick_crx(_: HWND) -> Option<PathBuf> {
    open(tr("Pilih berkas ekstensi (.crx)"), &["crx"])
}

pub fn pick_torrent(_: HWND) -> Option<PathBuf> {
    open("Open a BitTorrent file", &["torrent"])
}

pub fn pick_data(_: HWND) -> Option<PathBuf> {
    open(tr("Impor data Gennium"), &["json"])
}

pub fn pick_csv(_: HWND) -> Option<PathBuf> {
    open(tr("Impor kata sandi"), &["csv"])
}

pub fn pick_folder(_: HWND, title: &str) -> windows::core::Result<Option<PathBuf>> {
    let d = dialog(title, &[]);
    Ok(path(wait(|done| d.select_folder(main_widget().as_ref(), gio::Cancellable::NONE, done))))
}

/// The dialog always asks before replacing a file, and never fails to open.
pub fn save_file_as(_: HWND, start: &Path, _over: bool) -> Result<Option<PathBuf>, ()> {
    Ok(save(tr("Simpan sebagai"), start))
}

/// What a dialog shows.
struct Ask<'a> {
    title: &'a str,
    text: &'a str,
    /// Boxes to fill in: a hint, the text to start with, and whether it is hidden.
    boxes: Vec<(&'a str, &'a str, bool)>,
    yes: &'a str,
    no: bool,
    /// Offer to have no more dialogs from this site.
    again: bool,
    /// Enter does not agree: the key may still be meant for the page.
    careful: bool,
}

/// `then` hears the content of the boxes, or None for "Cancel", and whether the user wants no more dialogs.
fn show(a: Ask, then: impl FnOnce(Option<Vec<String>>, bool) + 'static) {
    let all = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).margin_top(18).margin_bottom(14).margin_start(20).margin_end(20).build();
    let line = |t: &str, class: &str| {
        let l = gtk::Label::builder().label(t).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).max_width_chars(48).xalign(0.0).selectable(false).build();
        l.add_css_class(class);
        l
    };
    if !a.title.is_empty() {
        all.append(&line(a.title, "heading"));
    }
    if !a.text.is_empty() {
        all.append(&line(a.text, "body"));
    }
    let win = gtk::Window::builder().title(crate::look::NAME).modal(true).resizable(false).default_width(380).destroy_with_parent(true).build();
    win.set_transient_for(main_widget().as_ref());
    let fields: Vec<gtk::Entry> = a.boxes.iter().map(|(hint, text, hidden)| {
        let e = gtk::Entry::builder().placeholder_text(*hint).text(*text).visibility(!hidden).activates_default(true).build();
        all.append(&e);
        e
    }).collect();
    let fields_empty = fields.is_empty();
    let enough = gtk::CheckButton::with_label(tr("Jangan tampilkan dialog lagi dari situs ini"));
    if a.again {
        all.append(&enough);
    }
    let row = gtk::Box::builder().spacing(8).halign(gtk::Align::End).margin_top(6).build();
    let then = Rc::new(RefCell::new(Some(then)));
    let done = {
        let (win, fields) = (win.clone(), fields.clone());
        Rc::new(move |yes: bool| {
            let Some(f) = then.take() else { return };
            win.destroy();
            f(yes.then(|| fields.iter().map(|e| e.text().to_string()).collect()), enough.is_active());
        })
    };
    if a.no {
        let b = gtk::Button::with_label(tr("Batal"));
        let d = done.clone();
        b.connect_clicked(move |_| d(false));
        row.append(&b);
    }
    let b = gtk::Button::with_label(a.yes);
    if !a.careful {
        b.add_css_class("suggested-action");
        win.set_default_widget(Some(&b));
    }
    let d = done.clone();
    b.connect_clicked(move |_| d(true));
    row.append(&b);
    all.append(&row);
    let k = gtk::EventControllerKey::new();
    let d = done.clone();
    k.connect_key_pressed(move |_, k, _, _| {
        if k == gtk::gdk::Key::Escape {
            d(false);
        }
        gtk::glib::Propagation::Proceed
    });
    win.add_controller(k);
    win.connect_close_request(move |_| {
        done(false);
        gtk::glib::Propagation::Stop
    });
    win.set_child(Some(&all));
    if !a.careful && fields_empty {
        GtkWindowExt::set_focus(&win, Some(&b));
    }
    win.present();
}

/// `alert`, `confirm`, and `prompt` of a website. `input`: the text to start with, when it asks for one. `again`: it has
/// shown one before; `then` also hears whether the user wants no more of them.
pub fn page(host: &str, text: &str, cancel: bool, input: Option<&str>, again: bool, then: impl FnOnce(Option<String>, bool) + 'static) {
    let text: String = text.chars().take(2000).collect();
    let title = if host.is_empty() { crate::look::NAME } else { host };
    show(Ask { title, text: &text, boxes: input.iter().map(|t| ("", *t, false)).collect(), yes: tr("Oke"), no: cancel, again, careful: false }, |r, enough| {
        then(r.map(|v| v.into_iter().next().unwrap_or_default()), enough)
    });
}

/// Before an address is handed to another program.
pub fn leave(site: &str, program: &str, url: &str, then: impl FnOnce(bool) + 'static) {
    let title = if site.is_empty() { trf("Buka {}?", &[&program]) } else { trf("{} ingin membuka {}", &[&site, &program]) };
    let text: String = url.chars().take(300).collect();
    show(Ask { title: &title, text: &text, boxes: vec![], yes: tr("Buka"), no: true, again: false, careful: true }, |r, _| then(r.is_some()));
}

/// Before a website may use the camera, the microphone, or the place of the computer.
pub fn permit(site: &str, what: &str, then: impl FnOnce(bool) + 'static) {
    show(Ask { title: &trf("{} ingin memakai: {}", &[&site, &what]), text: "", boxes: vec![], yes: tr("Izinkan"), no: true, again: false, careful: true }, |r, _| then(r.is_some()));
}

/// User name and password for a site that asks for them in the old way, through HTTP itself.
pub fn sign_in(host: &str, again: bool, then: impl FnOnce(Option<(String, String)>, bool) + 'static) {
    let boxes = vec![(tr("Nama pengguna"), "", false), (tr("Kata sandi"), "", true)];
    show(Ask { title: &trf("Masuk ke {}", &[&host]), text: "", boxes, yes: tr("Masuk"), no: true, again, careful: false }, |r, enough| {
        then(r.and_then(|v| <[String; 2]>::try_from(v).ok()).map(|[u, p]| (u, p)), enough)
    });
}
