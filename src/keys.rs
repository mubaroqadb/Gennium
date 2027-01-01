//! Keyboard shortcuts: the built-in ones, and the ones the user chose in their place.
use crate::app::Cmd;
use std::cell::RefCell;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

pub const CTRL: u32 = 1 << 16;
pub const SHIFT: u32 = 1 << 17;
pub const ALT: u32 = 1 << 18;

const fn ctrl(k: VIRTUAL_KEY) -> u32 {
    CTRL | k.0 as u32
}
const fn ctrl_shift(k: VIRTUAL_KEY) -> u32 {
    CTRL | SHIFT | k.0 as u32
}
const fn alt(k: VIRTUAL_KEY) -> u32 {
    ALT | k.0 as u32
}
const fn plain(k: VIRTUAL_KEY) -> u32 {
    k.0 as u32
}

/// One thing a shortcut can do. A chord is a virtual key plus `CTRL`, `SHIFT`, and `ALT`.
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

pub const ACTS: &[Act] = &[
    act("new-tab", "Tab baru", Cmd::NewTab, ctrl(VK_T), &[ctrl(VK_N)]),
    act("ember", "Tab Meteor", Cmd::Burn, ctrl_shift(VK_E), &[]),
    act("container", "Tab kontainer", Cmd::Jar, ctrl_shift(VK_OEM_PERIOD), &[]),
    act("close-tab", "Tutup tab", Cmd::CloseTab, ctrl(VK_W), &[ctrl(VK_F4)]),
    act("reopen", "Buka lagi tab tertutup", Cmd::Reopen, ctrl_shift(VK_T), &[]),
    act("next-tab", "Tab berikutnya", Cmd::NextTab, ctrl(VK_TAB), &[ctrl(VK_NEXT)]),
    act("previous-tab", "Tab sebelumnya", Cmd::PrevTab, ctrl_shift(VK_TAB), &[ctrl(VK_PRIOR)]),
    act("address", "Kotak alamat", Cmd::FocusUrl, ctrl(VK_L), &[ctrl(VK_K), plain(VK_F6), alt(VK_D)]),
    act("reload", "Muat ulang", Cmd::Reload, plain(VK_F5), &[ctrl(VK_R)]),
    act("back", "Kembali", Cmd::Back, alt(VK_LEFT), &[]),
    act("forward", "Maju", Cmd::Forward, alt(VK_RIGHT), &[]),
    act("home", "Home page", Cmd::Home, alt(VK_HOME), &[]),
    act("bookmark", "Bookmark halaman", Cmd::Star, ctrl(VK_D), &[]),
    act("bookmarks", "Semua bookmark", Cmd::Bookmarks, ctrl_shift(VK_O), &[]),
    act("bookmarks-bar", "Bar bookmark", Cmd::ToggleBar, ctrl_shift(VK_B), &[]),
    act("history", "Riwayat", Cmd::History, ctrl(VK_H), &[]),
    act("downloads", "Unduhan", Cmd::Downloads, ctrl(VK_J), &[]),
    act("save-page", "Simpan halaman", Cmd::SavePage, ctrl(VK_S), &[]),
    act("private", "Jendela privat", Cmd::Private, ctrl_shift(VK_N), &[]),
    act("full-screen", "Layar penuh", Cmd::Fullscreen, plain(VK_F11), &[]),
    #[cfg(not(target_os = "linux"))] // WebKitGTK has no small window for videos
    act("pip", "Video di jendela kecil", Cmd::Pip, alt(VK_P), &[]),
    act("translate", "Terjemahkan halaman", Cmd::Translate, alt(VK_T), &[]),
    act("vertical-tabs", "Tab vertikal", Cmd::SideTabs, ctrl_shift(VK_OEM_COMMA), &[]),
];

thread_local! {
    /// The shortcut in use for each entry of `ACTS`.
    static NOW: RefCell<Vec<u32>> = RefCell::new(ACTS.iter().map(|a| a.main).collect());
}

/// The key together with the modifiers held right now.
pub fn held(vk: u16) -> u32 {
    let down = |k: VIRTUAL_KEY, bit| if unsafe { GetKeyState(k.0 as i32) } < 0 { bit } else { 0 };
    vk as u32 | down(VK_CONTROL, CTRL) | down(VK_SHIFT, SHIFT) | down(VK_MENU, ALT)
}

/// What the chord does, if anything.
pub fn find(chord: u32) -> Option<Cmd> {
    // Ctrl+1 to Ctrl+9 pick a tab and cannot be changed.
    if (ctrl(VK_1)..=ctrl(VK_9)).contains(&chord) {
        return Some(Cmd::TabN((chord - ctrl(VK_1)) as usize));
    }
    let at = NOW.with_borrow(|n| n.iter().position(|c| *c == chord));
    at.map(|i| &ACTS[i]).or_else(|| ACTS.iter().find(|a| a.also.contains(&chord))).map(|a| a.cmd)
}

/// A built-in shortcut the user moved elsewhere. The web engine knows some of them too and must leave them alone.
pub fn given_up(chord: u32) -> bool {
    ACTS.iter().any(|a| a.main == chord) && find(chord).is_none()
}

pub fn now(i: usize) -> u32 {
    NOW.with_borrow(|n| n[i])
}

/// The entry that already uses `chord`, other than `i`.
pub fn taken(i: usize, chord: u32) -> Option<&'static Act> {
    NOW.with_borrow(|n| (0..n.len()).find(|j| *j != i && n[*j] == chord)).map(|j| &ACTS[j])
}

/// Whether the user may choose this chord. Typing, editing, and Windows itself keep theirs.
pub fn allowed(chord: u32) -> bool {
    let k = VIRTUAL_KEY(chord as u16);
    let (c, s, a) = (chord & CTRL != 0, chord & SHIFT != 0, chord & ALT != 0);
    if c && a {
        return false; // AltGr types characters
    }
    let letter = (VK_A.0..=VK_Z.0).contains(&k.0);
    let digit = (VK_0.0..=VK_9.0).contains(&k.0);
    let sign = matches!(
        k,
        VK_OEM_1 | VK_OEM_2 | VK_OEM_3 | VK_OEM_4 | VK_OEM_5 | VK_OEM_6 | VK_OEM_7 | VK_OEM_102 | VK_OEM_COMMA | VK_OEM_PERIOD
    );
    let zoom = matches!(k, VK_OEM_PLUS | VK_OEM_MINUS);
    match k {
        // F3 searches on, F7 and F12 belong to the web engine, F10 opens menus.
        VK_F1 | VK_F2 | VK_F5 | VK_F6 | VK_F8 | VK_F9 | VK_F11 => true,
        VK_F4 => c && !s,
        VK_TAB | VK_PRIOR | VK_NEXT => c,
        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END => a,
        VK_A | VK_C | VK_F | VK_P | VK_X | VK_Y if c && !s => false,
        VK_G | VK_I | VK_V | VK_Z if c => false,
        _ if digit => a,
        _ if zoom => a,
        _ => (letter || sign) && (c || a),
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
    NOW.with_borrow(|n| n.iter().zip(ACTS).filter(|(c, a)| **c != a.main).map(|(c, a)| (a.id.to_string(), *c)).collect())
}

/// The names of the keys, in the order they are pressed.
pub fn names(chord: u32) -> Vec<String> {
    let mut v: Vec<String> = [(CTRL, "Ctrl"), (SHIFT, "Shift"), (ALT, "Alt")].iter().filter(|m| chord & m.0 != 0).map(|m| m.1.into()).collect();
    let k = VIRTUAL_KEY(chord as u16);
    v.push(match k {
        VK_TAB => "Tab".into(),
        VK_LEFT => "←".into(),
        VK_RIGHT => "→".into(),
        VK_UP => "↑".into(),
        VK_DOWN => "↓".into(),
        VK_HOME => "Home".into(),
        VK_END => "End".into(),
        VK_PRIOR => "PgUp".into(),
        VK_NEXT => "PgDn".into(),
        _ if (VK_F1.0..=VK_F24.0).contains(&k.0) => format!("F{}", k.0 - VK_F1.0 + 1),
        // The character printed on the key depends on the keyboard layout.
        _ => char::from_u32(unsafe { MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_CHAR) } & 0xffff)
            .filter(|c| !c.is_control())
            .map_or_else(|| "?".into(), |c| c.to_uppercase().collect()),
    });
    v
}

/// Find in page. It belongs to the web engine and cannot be changed.
pub fn find_names() -> Vec<String> {
    vec!["Ctrl".into(), "F".into()]
}

/// A fixed shortcut such as "Ctrl+C", the way it is shown on this system.
pub fn shown(s: &str) -> std::borrow::Cow<'_, str> {
    s.into()
}

/// A shortcut as text: "Ctrl+Shift+T".
pub fn label(chord: u32) -> String {
    names(chord).join("+")
}

/// The shortcut of a command as text for menus; empty when it has none.
pub fn text(cmd: Cmd) -> String {
    ACTS.iter().position(|a| a.cmd == cmd).map_or_else(String::new, |i| label(now(i)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pintasan() {
        assert_eq!(find(ctrl(VK_T)), Some(Cmd::NewTab));
        assert_eq!(find(ctrl(VK_N)), Some(Cmd::NewTab));
        assert_eq!(find(ctrl_shift(VK_T)), Some(Cmd::Reopen));
        assert_eq!(find(ctrl_shift(VK_E)), Some(Cmd::Burn));
        assert_eq!(find(alt(VK_T)), Some(Cmd::Translate));
        assert_eq!(find(ctrl(VK_9)), Some(Cmd::TabN(8)));
        assert_eq!(find(plain(VK_T)), None);
        // AltGr (Ctrl+Alt) is used for typing, not for shortcuts.
        assert_eq!(find(CTRL | alt(VK_D)), None);
    }

    #[test]
    fn bawaan_sah_dan_tidak_kembar() {
        let all: Vec<u32> = ACTS.iter().flat_map(|a| std::iter::once(a.main).chain(a.also.iter().copied())).collect();
        for (n, c) in all.iter().enumerate() {
            assert!(allowed(*c), "{:?}", names(*c));
            assert!(!all[..n].contains(c), "{:?}", names(*c));
        }
        for a in ACTS {
            assert!(include_str!("../assets/lang.txt").contains(&format!("\n{}|", a.label)), "{}", a.label);
        }
    }

    #[test]
    fn pintasan_sendiri() {
        let own = |v: &[(&str, u32)]| set(&v.iter().map(|x| (x.0.to_string(), x.1)).collect::<Vec<_>>());
        own(&[("translate", alt(VK_OEM_PERIOD))]);
        assert_eq!(find(alt(VK_OEM_PERIOD)), Some(Cmd::Translate));
        assert_eq!(find(alt(VK_T)), None);
        assert!(given_up(alt(VK_T)) && !given_up(ctrl(VK_T)));
        // A second built-in shortcut gives way to the user's choice.
        own(&[("history", ctrl(VK_R))]);
        assert_eq!(find(ctrl(VK_R)), Some(Cmd::History));
        assert_eq!(find(plain(VK_F5)), Some(Cmd::Reload));
        // Swapped pairs stay; doubles, unknown names, and copy do not.
        own(&[("history", ctrl(VK_J)), ("downloads", ctrl(VK_H))]);
        assert_eq!((find(ctrl(VK_J)), find(ctrl(VK_H))), (Some(Cmd::History), Some(Cmd::Downloads)));
        own(&[("history", ctrl(VK_T)), ("nothing", alt(VK_Q)), ("translate", ctrl(VK_C))]);
        assert_eq!((find(ctrl(VK_T)), find(ctrl(VK_H))), (Some(Cmd::NewTab), Some(Cmd::History)));
        assert_eq!((find(alt(VK_Q)), find(ctrl(VK_C))), (None, None));
        assert!(!allowed(ctrl(VK_1)) && !allowed(alt(VK_F4)) && !allowed(plain(VK_A)) && !allowed(SHIFT | VK_A.0 as u32));
        own(&[]);
        let i = ACTS.iter().position(|a| a.id == "translate").unwrap();
        assert_eq!(taken(i, ctrl(VK_T)).map(|a| a.id), Some("new-tab"));
        assert_eq!(choose(i, alt(VK_Q)), vec![("translate".to_string(), alt(VK_Q))]);
        assert!(choose(i, alt(VK_T)).is_empty());
    }
}
