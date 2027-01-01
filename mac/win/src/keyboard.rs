//! Virtual key numbers, and how they follow from the keys of a Mac. Command takes the place of Ctrl and Option that of
//! Alt, so that every shortcut of the shared code works with the usual Mac key.
use objc2_app_kit::{NSEvent, NSEventModifierFlags};

pub use crate::vk::*;

/// The virtual key of a key press. Letters follow the keyboard layout; everything else follows the position.
pub fn from_event(e: &NSEvent) -> VIRTUAL_KEY {
    let k = match e.keyCode() {
        0x33 => VK_BACK,
        0x30 => VK_TAB,
        0x24 | 0x4c => VK_RETURN,
        0x35 => VK_ESCAPE,
        0x31 => VK_SPACE,
        0x74 => VK_PRIOR,
        0x79 => VK_NEXT,
        0x77 => VK_END,
        0x73 => VK_HOME,
        0x7b => VK_LEFT,
        0x7e => VK_UP,
        0x7c => VK_RIGHT,
        0x7d => VK_DOWN,
        0x75 => VK_DELETE,
        0x7a => VK_F1,
        0x78 => VK_F2,
        0x63 => VK_F3,
        0x76 => VK_F4,
        0x60 => VK_F5,
        0x61 => VK_F6,
        0x62 => VK_F7,
        0x64 => VK_F8,
        0x65 => VK_F9,
        0x6d => VK_F10,
        0x67 => VK_F11,
        0x6f => VK_F12,
        // The digit row, also on layouts where digits need Shift.
        0x1d => VK_0,
        0x12 => VK_1,
        0x13 => VK_2,
        0x14 => VK_3,
        0x15 => VK_4,
        0x17 => VK_5,
        0x16 => VK_6,
        0x1a => VK_7,
        0x1c => VK_8,
        0x19 => VK_9,
        _ => VIRTUAL_KEY(0),
    };
    if k.0 != 0 {
        return k;
    }
    // Without any modifier, so that Shift and Option do not turn the key into another character.
    let plain = e.charactersByApplyingModifiers(NSEventModifierFlags::empty()).map(|s| s.to_string()).unwrap_or_default();
    match plain.chars().next().map(|c| c.to_ascii_uppercase()) {
        Some(c @ ('A'..='Z' | '0'..='9')) => VIRTUAL_KEY(c as u16),
        Some(c) => SIGNS.iter().find(|s| s.0 == c).map_or(VIRTUAL_KEY(0), |s| s.1),
        None => VIRTUAL_KEY(0),
    }
}

/// Command, Option, and Shift stand for Ctrl, Alt, and Shift. Negative while the key is down.
pub unsafe fn GetKeyState(k: i32) -> i16 {
    let now = crate::host::modifiers();
    let want = match VIRTUAL_KEY(k as u16) {
        VK_CONTROL => NSEventModifierFlags::Command,
        VK_MENU => NSEventModifierFlags::Option,
        VK_SHIFT => NSEventModifierFlags::Shift,
        _ => return 0,
    };
    if now.contains(want) { -1 } else { 0 }
}
