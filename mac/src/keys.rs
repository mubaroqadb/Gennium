//! Keyboard shortcuts for the Mac. The same functions as `src/keys.rs`, with the keys Mac browsers use: Command where
//! Windows has Ctrl. A chord is a virtual key plus `CTRL` (Command), `SHIFT`, `ALT` (Option), and `REAL` (Control).
use crate::app::Cmd;
use std::borrow::Cow;
use std::cell::RefCell;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub const CTRL: u32 = 1 << 16;
pub const SHIFT: u32 = 1 << 17;
pub const ALT: u32 = 1 << 18;
pub const REAL: u32 = 1 << 19;

const fn cmd(k: VIRTUAL_KEY) -> u32 {
    CTRL | k.0 as u32
}
const fn cmd_shift(k: VIRTUAL_KEY) -> u32 {
    CTRL | SHIFT | k.0 as u32
}
const fn cmd_alt(k: VIRTUAL_KEY) -> u32 {
    CTRL | ALT | k.0 as u32
}
const fn plain(k: VIRTUAL_KEY) -> u32 {
    k.0 as u32
}

pub struct Act {
    /// Name in the settings file; never translated.
    id: &'static str,
    pub label: &'static str,
    cmd: Cmd,
    /// The built-in shortcut, shown in Settings and in menus.
    pub main: u32,
    /// Other built-in shortcuts for the same thing. They give way when the user picks one of them for something else.
    also: &'static [u32],
}

impl Act {
    pub fn command(&self) -> Cmd {
        self.cmd
    }
}

const fn act(id: &'static str, label: &'static str, cmd: Cmd, main: u32, also: &'static [u32]) -> Act {
    Act { id, label, cmd, main, also }
}

pub const ACTS: [Act; 23] = [
    act("new-tab", "Tab baru", Cmd::NewTab, cmd(VK_T), &[cmd(VK_N)]),
    act("ember", "Tab Meteor", Cmd::Burn, cmd_shift(VK_E), &[]),
    act("container", "Tab kontainer", Cmd::Jar, cmd_shift(VK_OEM_PERIOD), &[]),
    act("close-tab", "Tutup tab", Cmd::CloseTab, cmd(VK_W), &[]),
    act("reopen", "Buka lagi tab tertutup", Cmd::Reopen, cmd_shift(VK_T), &[]),
    act("next-tab", "Tab berikutnya", Cmd::NextTab, REAL | plain(VK_TAB), &[cmd_shift(VK_OEM_6), cmd_alt(VK_RIGHT)]),
    act("previous-tab", "Tab sebelumnya", Cmd::PrevTab, REAL | SHIFT | plain(VK_TAB), &[cmd_shift(VK_OEM_4), cmd_alt(VK_LEFT)]),
    act("address", "Kotak alamat", Cmd::FocusUrl, cmd(VK_L), &[cmd(VK_K), plain(VK_F6)]),
    act("reload", "Muat ulang", Cmd::Reload, cmd(VK_R), &[plain(VK_F5)]),
    act("back", "Kembali", Cmd::Back, cmd(VK_OEM_4), &[]),
    act("forward", "Maju", Cmd::Forward, cmd(VK_OEM_6), &[]),
    act("home", "Home page", Cmd::Home, cmd_shift(VK_H), &[]),
    act("bookmark", "Bookmark halaman", Cmd::Star, cmd(VK_D), &[]),
    act("bookmarks", "Semua bookmark", Cmd::Bookmarks, cmd_shift(VK_O), &[cmd_alt(VK_B)]),
    act("bookmarks-bar", "Bar bookmark", Cmd::ToggleBar, cmd_shift(VK_B), &[]),
    act("history", "Riwayat", Cmd::History, cmd(VK_Y), &[]),
    act("downloads", "Unduhan", Cmd::Downloads, cmd_shift(VK_J), &[cmd_alt(VK_L)]),
    act("save-page", "Simpan halaman", Cmd::SavePage, cmd(VK_S), &[]),
    act("private", "Jendela privat", Cmd::Private, cmd_shift(VK_N), &[]),
    act("full-screen", "Layar penuh", Cmd::Fullscreen, REAL | cmd(VK_F), &[plain(VK_F11)]),
    act("pip", "Video di jendela kecil", Cmd::Pip, cmd_alt(VK_P), &[]),
    act("translate", "Terjemahkan halaman", Cmd::Translate, cmd_alt(VK_T), &[]),
    act("vertical-tabs", "Tab vertikal", Cmd::SideTabs, cmd_shift(VK_OEM_COMMA), &[]),
];

/// Shortcuts every Mac browser has. On Windows the web engine knows them by itself. They cannot be changed.
const FIXED: [(u32, Cmd); 7] = [
    (cmd(VK_OEM_PLUS), Cmd::ZoomIn),
    (cmd_shift(VK_OEM_PLUS), Cmd::ZoomIn),
    (cmd(VK_OEM_MINUS), Cmd::ZoomOut),
    (cmd(VK_0), Cmd::ZoomReset),
    (cmd(VK_P), Cmd::Print),
    (cmd(VK_OEM_COMMA), Cmd::Settings),
    (cmd(VK_Q), Cmd::Quit),
];

thread_local! {
    /// The shortcut in use for each entry of `ACTS`.
    static NOW: RefCell<Vec<u32>> = RefCell::new(ACTS.iter().map(|a| a.main).collect());
}

/// The key together with the modifiers held right now.
pub fn held(vk: u16) -> u32 {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags as M};
    let now = NSEvent::modifierFlags_class();
    let down = |m, bit| if now.contains(m) { bit } else { 0 };
    vk as u32 | down(M::Command, CTRL) | down(M::Shift, SHIFT) | down(M::Option, ALT) | down(M::Control, REAL)
}

/// What the chord does, if anything.
pub fn find(chord: u32) -> Option<Cmd> {
    // Command+1 to Command+9 pick a tab and cannot be changed.
    if (cmd(VK_1)..=cmd(VK_9)).contains(&chord) {
        return Some(Cmd::TabN((chord - cmd(VK_1)) as usize));
    }
    let at = NOW.with_borrow(|n| n.iter().position(|c| *c == chord));
    at.map(|i| &ACTS[i]).or_else(|| ACTS.iter().find(|a| a.also.contains(&chord))).map(|a| a.cmd).or_else(|| FIXED.iter().find(|f| f.0 == chord).map(|f| f.1))
}

pub fn now(i: usize) -> u32 {
    NOW.with_borrow(|n| n[i])
}

/// The shortcut in use for a command, also the fixed ones.
pub fn of(c: Cmd) -> Option<u32> {
    ACTS.iter().position(|a| a.cmd == c).map(now).or_else(|| FIXED.iter().find(|f| f.1 == c).map(|f| f.0))
}

/// The entry that already uses `chord`, other than `i`.
pub fn taken(i: usize, chord: u32) -> Option<&'static Act> {
    NOW.with_borrow(|n| (0..n.len()).find(|j| *j != i && n[*j] == chord)).map(|j| &ACTS[j])
}

/// Whether the user may choose this chord. Typing, editing, and macOS itself keep theirs.
pub fn allowed(chord: u32) -> bool {
    let k = VIRTUAL_KEY(chord as u16);
    let (c, s, a, r) = (chord & CTRL != 0, chord & SHIFT != 0, chord & ALT != 0, chord & REAL != 0);
    let letter = (VK_A.0..=VK_Z.0).contains(&k.0);
    let sign = matches!(k, VK_OEM_1 | VK_OEM_2 | VK_OEM_4 | VK_OEM_5 | VK_OEM_6 | VK_OEM_7 | VK_OEM_COMMA | VK_OEM_PERIOD);
    if FIXED.iter().any(|f| f.0 == chord) {
        return false;
    }
    match k {
        VK_F1 | VK_F2 | VK_F4 | VK_F5 | VK_F6 | VK_F7 | VK_F8 | VK_F9 | VK_F10 | VK_F11 | VK_F12 => true,
        VK_TAB => r && !c && !a,
        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => c && a,
        // Copy, paste, undo, find, hide, minimize, and quit.
        VK_A | VK_C | VK_X | VK_F | VK_G | VK_H | VK_M | VK_Q | VK_V | VK_Z if c && !a && !r && !(s && k == VK_H) => false,
        // Option with a letter types a character, and Control moves the cursor.
        _ => (letter || sign) && c,
    }
}

/// Take over the user's choices. Unknown names, chords that are not allowed, and doubles are left out.
pub fn set(own: &[(String, u32)]) {
    let mut v: Vec<u32> = ACTS.iter().map(|a| a.main).collect();
    for (id, chord) in own.iter().filter(|o| allowed(o.1)) {
        if let Some(i) = ACTS.iter().position(|a| a.id == id) {
            v[i] = *chord;
        }
    }
    while let Some(i) = (0..v.len()).find(|i| v[*i] != ACTS[*i].main && v.iter().filter(|c| **c == v[*i]).count() > 1) {
        v[i] = ACTS[i].main;
    }
    NOW.set(v);
}

/// Use `chord` for entry `i`, and return the list for the settings file.
pub fn choose(i: usize, chord: u32) -> Vec<(String, u32)> {
    NOW.with_borrow_mut(|n| n[i] = chord);
    NOW.with_borrow(|n| n.iter().zip(&ACTS).filter(|(c, a)| **c != a.main).map(|(c, a)| (a.id.to_string(), *c)).collect())
}

/// The signs of the keys, in the order macOS writes them.
pub fn names(chord: u32) -> Vec<String> {
    let mut v: Vec<String> = [(REAL, "⌃"), (ALT, "⌥"), (SHIFT, "⇧"), (CTRL, "⌘")].iter().filter(|m| chord & m.0 != 0).map(|m| m.1.into()).collect();
    let k = VIRTUAL_KEY(chord as u16);
    v.push(match k {
        VK_TAB => "⇥".into(),
        VK_LEFT => "←".into(),
        VK_RIGHT => "→".into(),
        VK_UP => "↑".into(),
        VK_DOWN => "↓".into(),
        _ if (VK_F1.0..=VK_F24.0).contains(&k.0) => format!("F{}", k.0 - VK_F1.0 + 1),
        _ => sign(k).map_or("?".into(), String::from),
    });
    v
}

/// A shortcut as text, written as macOS does: "⇧⌘T".
pub fn label(chord: u32) -> String {
    names(chord).concat()
}

/// The shortcut of a command as text for menus; empty when it has none.
pub fn text(c: Cmd) -> String {
    of(c).map_or_else(String::new, label)
}

/// Find in page. It cannot be changed.
pub fn find_names() -> Vec<String> {
    vec!["⌘".into(), "F".into()]
}

/// A shortcut as macOS shows it: "Ctrl+Shift+T" becomes "⇧⌘T".
pub fn shown(s: &str) -> Cow<'_, str> {
    if !s.contains('+') || s.starts_with(['⌃', '⌥', '⇧', '⌘']) {
        return s.into();
    }
    let parts: Vec<&str> = s.split('+').map(|p| match p { "Ctrl" => "⌘", "Alt" => "⌥", "Shift" => "⇧", p => p }).collect();
    let (last, marks) = parts.split_last().unwrap();
    let mut out: String = ["⌃", "⌥", "⇧", "⌘"].into_iter().filter(|m| marks.contains(m)).collect();
    out.push_str(last);
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pintasan() {
        assert_eq!(find(cmd(VK_T)), Some(Cmd::NewTab));
        assert_eq!(find(REAL | VK_TAB.0 as u32), Some(Cmd::NextTab));
        assert_eq!(find(cmd(VK_9)), Some(Cmd::TabN(8)));
        assert_eq!(find(cmd(VK_OEM_PLUS)), Some(Cmd::ZoomIn));
        assert_eq!((find(plain(VK_T)), find(cmd(VK_C)), find(cmd(VK_H))), (None, None, None));
        assert_eq!((shown("Ctrl+Shift+T").as_ref(), shown("⌘+").as_ref(), shown("HD").as_ref()), ("⇧⌘T", "⌘+", "HD"));
        assert_eq!(text(Cmd::SideTabs), "⇧⌘,");
        assert_eq!(shown(&text(Cmd::Fullscreen)), "⌃⌘F");
    }

    #[test]
    fn bawaan_sah_dan_tidak_kembar() {
        let all: Vec<u32> = ACTS.iter().flat_map(|a| std::iter::once(a.main).chain(a.also.iter().copied())).chain(FIXED.iter().map(|f| f.0)).collect();
        for (n, c) in all.iter().enumerate() {
            assert!(!all[..n].contains(c), "{:?}", names(*c));
        }
        for a in &ACTS {
            assert!(allowed(a.main), "{:?}", names(a.main));
            assert!(include_str!("../../assets/lang.txt").contains(&format!("\n{}|", a.label)), "{}", a.label);
        }
    }

    #[test]
    fn pintasan_sendiri() {
        let own = |v: &[(&str, u32)]| set(&v.iter().map(|x| (x.0.to_string(), x.1)).collect::<Vec<_>>());
        own(&[("history", cmd_shift(VK_Y)), ("pip", cmd(VK_C)), ("nothing", cmd_alt(VK_Q))]);
        assert_eq!((find(cmd_shift(VK_Y)), find(cmd(VK_Y)), find(cmd_alt(VK_P))), (Some(Cmd::History), None, Some(Cmd::Pip)));
        own(&[]);
        let i = ACTS.iter().position(|a| a.id == "pip").unwrap();
        assert_eq!(taken(i, cmd(VK_T)).map(|a| a.id), Some("new-tab"));
        assert_eq!(choose(i, cmd_alt(VK_Q)), vec![("pip".to_string(), cmd_alt(VK_Q))]);
        assert!(choose(i, cmd_alt(VK_P)).is_empty());
    }
}
