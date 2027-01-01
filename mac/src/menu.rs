//! The menu bar. Its entries do what the shortcuts of the shared code do, and show the ones in use.
use crate::app::{post, Cmd, Ev};
use crate::keys;
use crate::lang::tr;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;
use windows::host::mtm;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// What an entry does. Its place in this list is the tag of the menu item.
const DO: [Cmd; 29] = [
    Cmd::NewTab, Cmd::Private, Cmd::Burn, Cmd::Reopen, Cmd::CloseTab, Cmd::SavePage, Cmd::Print, Cmd::Reload, Cmd::ZoomIn, Cmd::ZoomOut, Cmd::ZoomReset, Cmd::Reader,
    Cmd::Translate, Cmd::Pip, Cmd::ToggleBar, Cmd::SideTabs, Cmd::Fullscreen, Cmd::Back, Cmd::Forward, Cmd::Home, Cmd::History, Cmd::Star, Cmd::Bookmarks, Cmd::Downloads,
    Cmd::Extensions, Cmd::NextTab, Cmd::PrevTab, Cmd::Memory, Cmd::Jar,
];
const SETTINGS: isize = 100;
const ABOUT: isize = 101;
const FIND: isize = 102;
const FIND_NEXT: isize = 103;
const FIND_BACK: isize = 104;
const PASTE_GO: isize = 105;
const ADDRESS: isize = 106;
const QUIT: isize = 107;

define_class!(
    // SAFETY: a plain object on the main thread that menu items call.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GenniumMenus"]
    #[ivars = ()]
    pub struct Hand;

    unsafe impl NSObjectProtocol for Hand {}

    impl Hand {
        #[unsafe(method(genniumDo:))]
        fn act(&self, i: &NSMenuItem) {
            match i.tag() {
                SETTINGS => post(Ev::Cmd(Cmd::Settings)),
                ABOUT => post(Ev::Section(crate::ABOUT)),
                FIND => crate::find_here(),
                FIND_NEXT => crate::find::go(true),
                FIND_BACK => crate::find::go(false),
                PASTE_GO => post(Ev::PasteGo),
                ADDRESS => post(Ev::Cmd(Cmd::FocusUrl)),
                QUIT => post(Ev::Cmd(Cmd::Quit)),
                n => _ = DO.get(n as usize).map(|c| post(Ev::Cmd(*c))),
            }
        }
        // An open dialog keeps the shortcuts for itself.
        #[unsafe(method(validateMenuItem:))]
        fn valid(&self, _i: &NSMenuItem) -> bool {
            !crate::app::POP_OPEN.get()
        }
    }

    unsafe impl NSMenuDelegate for Hand {
        // Language and shortcuts can change while Gennium runs.
        #[unsafe(method(menuNeedsUpdate:))]
        fn fresh(&self, m: &NSMenu) {
            self.fill(m);
        }
    }
);

/// Titles of the menus, in order. The first one shows the name of the program instead.
const BAR: [&str; 7] = [crate::look::NAME, "Berkas", "Sunting", "Lihat", "Riwayat", "Bookmark", "Jendela"];

/// Build the menu bar. The returned object has to live as long as Gennium.
pub fn build() -> Retained<Hand> {
    // SAFETY: NSObject's initializer.
    let hand: Retained<Hand> = unsafe { msg_send![super(Hand::alloc(mtm()).set_ivars(())), init] };
    let bar = NSMenu::new(mtm());
    for (n, name) in BAR.iter().enumerate() {
        let (i, m) = (NSMenuItem::new(mtm()), NSMenu::new(mtm()));
        m.setDelegate(Some(ProtocolObject::from_ref(&*hand)));
        m.setTitle(&NSString::from_str(tr(name)));
        i.setSubmenu(Some(&m));
        i.setTag(n as isize);
        bar.addItem(&i);
        hand.fill(&m);
    }
    NSApplication::sharedApplication(mtm()).setMainMenu(Some(&bar));
    hand
}

/// Key and modifiers of a chord in the form menus want.
fn key(chord: u32) -> (String, NSEventModifierFlags) {
    let k = VIRTUAL_KEY(chord as u16);
    let c = match k {
        VK_TAB => "\t".into(),
        VK_LEFT => "\u{F702}".into(),
        VK_RIGHT => "\u{F703}".into(),
        VK_UP => "\u{F700}".into(),
        VK_DOWN => "\u{F701}".into(),
        _ if (VK_F1.0..=VK_F24.0).contains(&k.0) => char::from_u32(0xF704 + (k.0 - VK_F1.0) as u32).unwrap_or(' ').to_string(),
        _ => sign(k).map_or(String::new(), |c| c.to_ascii_lowercase().to_string()),
    };
    let mut m = NSEventModifierFlags::empty();
    for (bit, flag) in [(keys::CTRL, NSEventModifierFlags::Command), (keys::SHIFT, NSEventModifierFlags::Shift), (keys::ALT, NSEventModifierFlags::Option), (keys::REAL, NSEventModifierFlags::Control)] {
        if chord & bit != 0 {
            m |= flag;
        }
    }
    (c, m)
}

impl Hand {
    fn fill(&self, m: &NSMenu) {
        let bar = NSApplication::sharedApplication(mtm()).mainMenu();
        let at = bar.and_then(|b| (0..b.numberOfItems()).find(|i| b.itemAtIndex(*i).and_then(|i| i.submenu()).is_some_and(|s| *s == *m)));
        // While the bar is being built, the title tells which menu this is.
        let at = at.map_or_else(|| BAR.iter().position(|b| m.title().to_string() == tr(b)).unwrap_or(0), |i| i as usize);
        m.setTitle(&NSString::from_str(tr(BAR[at])));
        m.removeAllItems();
        let add = |title: &str, what: Sel, own: Option<isize>, k: &str, flags: NSEventModifierFlags| {
            // SAFETY: `Hand` has `genniumDo:`; the other actions belong to AppKit and WebKit and find their receiver.
            unsafe {
                let i = NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm()), &NSString::from_str(tr(title)), Some(what), &NSString::from_str(k));
                i.setKeyEquivalentModifierMask(flags);
                if let Some(t) = own {
                    i.setTarget(Some(self as &AnyObject));
                    i.setTag(t);
                }
                m.addItem(&i);
            }
        };
        let cmd = |title: &str, c: Cmd| {
            let (k, f) = keys::of(c).map_or((String::new(), NSEventModifierFlags::empty()), key);
            add(title, sel!(genniumDo:), DO.iter().position(|d| *d == c).map(|n| n as isize), &k, f);
        };
        let own = |title: &str, tag: isize, chord: u32| {
            let (k, f) = if chord == 0 { (String::new(), NSEventModifierFlags::empty()) } else { key(chord) };
            add(title, sel!(genniumDo:), Some(tag), &k, f);
        };
        let mac = |title: &str, what: Sel, chord: u32| {
            let (k, f) = if chord == 0 { (String::new(), NSEventModifierFlags::empty()) } else { key(chord) };
            add(title, what, None, &k, f);
        };
        let line = || m.addItem(&NSMenuItem::separatorItem(mtm()));
        let c = |k: VIRTUAL_KEY| keys::CTRL | k.0 as u32;
        match at {
            0 => {
                own("Tentang Gennium", ABOUT, 0);
                line();
                own("Pengaturan…", SETTINGS, c(VK_OEM_COMMA));
                line();
                mac("Sembunyikan Gennium", sel!(hide:), c(VK_H));
                mac("Sembunyikan yang lain", sel!(hideOtherApplications:), keys::ALT | c(VK_H));
                mac("Tampilkan semua", sel!(unhideAllApplications:), 0);
                line();
                own("Keluar dari Gennium", QUIT, c(VK_Q));
            }
            1 => {
                cmd("Tab baru", Cmd::NewTab);
                cmd("Jendela privat", Cmd::Private);
                cmd("Tab Meteor", Cmd::Burn);
                cmd("Tab kontainer", Cmd::Jar);
                line();
                own("Kotak alamat", ADDRESS, c(VK_L));
                line();
                cmd("Tutup tab", Cmd::CloseTab);
                cmd("Buka lagi tab tertutup", Cmd::Reopen);
                line();
                cmd("Simpan halaman", Cmd::SavePage);
                cmd("Cetak", Cmd::Print);
            }
            2 => {
                mac("Urungkan", sel!(undo:), c(VK_Z));
                mac("Ulangi", sel!(redo:), keys::SHIFT | c(VK_Z));
                line();
                mac("Potong", sel!(cut:), c(VK_X));
                mac("Salin", sel!(copy:), c(VK_C));
                mac("Tempel", sel!(paste:), c(VK_V));
                own("Tempel dan buka", PASTE_GO, 0);
                mac("Pilih semua", sel!(selectAll:), c(VK_A));
                line();
                own("Cari di halaman", FIND, c(VK_F));
                own("Cari berikutnya", FIND_NEXT, c(VK_G));
                own("Cari sebelumnya", FIND_BACK, keys::SHIFT | c(VK_G));
            }
            3 => {
                cmd("Muat ulang", Cmd::Reload);
                line();
                cmd("Perbesar", Cmd::ZoomIn);
                cmd("Perkecil", Cmd::ZoomOut);
                cmd("Ukuran asli", Cmd::ZoomReset);
                line();
                cmd("Mode Baca", Cmd::Reader);
                cmd("Terjemahkan halaman", Cmd::Translate);
                cmd("Video di jendela kecil", Cmd::Pip);
                line();
                cmd("Bar bookmark", Cmd::ToggleBar);
                cmd("Tab vertikal", Cmd::SideTabs);
                cmd("Layar penuh", Cmd::Fullscreen);
            }
            4 => {
                cmd("Kembali", Cmd::Back);
                cmd("Maju", Cmd::Forward);
                cmd("Home page", Cmd::Home);
                line();
                cmd("Riwayat", Cmd::History);
            }
            5 => {
                cmd("Bookmark halaman", Cmd::Star);
                cmd("Semua bookmark", Cmd::Bookmarks);
            }
            _ => {
                mac("Kecilkan", sel!(performMiniaturize:), c(VK_M));
                mac("Zoom", sel!(performZoom:), 0);
                line();
                cmd("Tab berikutnya", Cmd::NextTab);
                cmd("Tab sebelumnya", Cmd::PrevTab);
                line();
                cmd("Unduhan", Cmd::Downloads);
                cmd("Ekstensi", Cmd::Extensions);
                cmd("Pemakaian memori", Cmd::Memory);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every title in the menu bar exists in all languages.
    #[test]
    fn judul_menu_diterjemahkan() {
        let src = include_str!("menu.rs").split("fn fill").nth(1).unwrap().split("#[cfg(test)]").next().unwrap();
        let all = [include_str!("../../assets/lang.txt"), include_str!("../lang.txt")].concat();
        let titles = ["cmd(\"", "own(\"", "mac(\""].iter().flat_map(|w| src.split(w).skip(1)).map(|p| p.split('"').next().unwrap()).chain(BAR.into_iter().skip(1));
        for t in titles {
            assert!(all.contains(&format!("\n{t}|")), "belum diterjemahkan: {t}");
        }
        for l in include_str!("../lang.txt").lines().filter(|l| !l.starts_with('#')) {
            let p: Vec<&str> = l.split('|').collect();
            let holes = p[0].matches("{}").count();
            assert!((23..=24).contains(&p.len()) && p.iter().all(|t| !t.is_empty() && t.matches("{}").count() == holes), "{l}");
        }
    }

    #[test]
    fn tombol_menu() {
        assert_eq!(key(keys::CTRL | keys::SHIFT | VK_T.0 as u32), ("t".into(), NSEventModifierFlags::Command | NSEventModifierFlags::Shift));
        assert_eq!(key(VK_F5.0 as u32).0, "\u{F708}");
    }
}
