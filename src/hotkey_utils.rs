use crate::core::get_current_hotkey;
use fltk::app;
use fltk::enums::{Key, Shortcut};
use serde::{Deserialize, Serialize};
use std::fmt;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct HotkeyCapture {
    pub modifiers: u32,
    pub vk_code: u32,
}

impl HotkeyCapture {
    pub fn new(modifiers: u32, vk_code: u32) -> Self {
        Self { modifiers, vk_code }
    }

    pub fn from_current() -> Self {
        get_current_hotkey()
    }
}

impl fmt::Display for HotkeyCapture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();

        if self.modifiers & MOD_CONTROL.0 != 0 {
            parts.push("Ctrl");
        }
        if self.modifiers & MOD_ALT.0 != 0 {
            parts.push("Alt");
        }
        if self.modifiers & MOD_SHIFT.0 != 0 {
            parts.push("Shift");
        }

        let key_str = vk_code_to_string(self.vk_code);
        parts.push(&key_str);

        write!(f, "{}", parts.join(" + "))
    }
}

pub fn vk_code_to_string(vk_code: u32) -> String {
    match vk_code {
        0x30..=0x39 => (vk_code as u8 as char).to_string(),
        0x41..=0x5A => (vk_code as u8 as char).to_string(),
        v if v >= VK_F1.0 as u32 && v <= VK_F12.0 as u32 => {
            format!("F{}", vk_code - VK_F1.0 as u32 + 1)
        }
        v if v == VK_RETURN.0 as u32 => "Enter".to_string(),
        v if v == VK_ESCAPE.0 as u32 => "Esc".to_string(),
        v if v == VK_TAB.0 as u32 => "Tab".to_string(),
        v if v == VK_BACK.0 as u32 => "Backspace".to_string(),
        v if v == VK_INSERT.0 as u32 => "Insert".to_string(),
        v if v == VK_DELETE.0 as u32 => "Delete".to_string(),
        v if v == VK_HOME.0 as u32 => "Home".to_string(),
        v if v == VK_END.0 as u32 => "End".to_string(),
        v if v == VK_PRIOR.0 as u32 => "PageUp".to_string(),
        v if v == VK_NEXT.0 as u32 => "PageDown".to_string(),
        v if v == VK_LEFT.0 as u32 => "Left".to_string(),
        v if v == VK_UP.0 as u32 => "Up".to_string(),
        v if v == VK_RIGHT.0 as u32 => "Right".to_string(),
        v if v == VK_DOWN.0 as u32 => "Down".to_string(),
        _ => format!("Key{:X}", vk_code),
    }
}

pub fn fltk_key_to_vk_code(key: Key) -> Option<u32> {
    let key_bits = key.bits() as u32;

    if key_bits >= 'a' as u32 && key_bits <= 'z' as u32 {
        return Some(key_bits - 32);
    }
    if key_bits >= 'A' as u32 && key_bits <= 'Z' as u32 {
        return Some(key_bits);
    }
    if key_bits >= '0' as u32 && key_bits <= '9' as u32 {
        return Some(key_bits);
    }

    match key {
        Key::F1 => Some(VK_F1.0 as u32),
        Key::F2 => Some(VK_F2.0 as u32),
        Key::F3 => Some(VK_F3.0 as u32),
        Key::F4 => Some(VK_F4.0 as u32),
        Key::F5 => Some(VK_F5.0 as u32),
        Key::F6 => Some(VK_F6.0 as u32),
        Key::F7 => Some(VK_F7.0 as u32),
        Key::F8 => Some(VK_F8.0 as u32),
        Key::F9 => Some(VK_F9.0 as u32),
        Key::F10 => Some(VK_F10.0 as u32),
        Key::F11 => Some(VK_F11.0 as u32),
        Key::F12 => Some(VK_F12.0 as u32),
        Key::Enter => Some(VK_RETURN.0 as u32),
        Key::Escape => Some(VK_ESCAPE.0 as u32),
        Key::BackSpace => Some(VK_BACK.0 as u32),
        Key::Tab => Some(VK_TAB.0 as u32),
        Key::Home => Some(VK_HOME.0 as u32),
        Key::End => Some(VK_END.0 as u32),
        Key::Insert => Some(VK_INSERT.0 as u32),
        Key::Delete => Some(VK_DELETE.0 as u32),
        Key::PageUp => Some(VK_PRIOR.0 as u32),
        Key::PageDown => Some(VK_NEXT.0 as u32),
        Key::Left => Some(VK_LEFT.0 as u32),
        Key::Right => Some(VK_RIGHT.0 as u32),
        Key::Up => Some(VK_UP.0 as u32),
        Key::Down => Some(VK_DOWN.0 as u32),
        _ => None,
    }
}

pub fn get_current_modifiers() -> u32 {
    let mut modifiers = 0u32;
    let state = app::event_state();

    if state.contains(Shortcut::Ctrl) {
        modifiers |= MOD_CONTROL.0;
    }
    if state.contains(Shortcut::Alt) {
        modifiers |= MOD_ALT.0;
    }
    if state.contains(Shortcut::Shift) {
        modifiers |= MOD_SHIFT.0;
    }

    modifiers
}
