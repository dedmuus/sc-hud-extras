//! Overlay hotkeys that work while Star Citizen has focus.
//!
//! The game blocks normal app hotkeys (`RegisterHotKey`) while it is in front, so the overlay
//! watches the keyboard with a Windows low-level keyboard hook, as Discord push-to-talk and OBS
//! do. Approved by Moose on 2026-12-20; it can be switched off in Settings.
//!
//! It only compares key presses with our own combos. Every key is passed on unchanged: nothing
//! is blocked, sent or injected, and the game process is never touched.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use tauri::AppHandle;

/// One of our combos: modifier bits, virtual-key code and the action id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combo {
    pub mods: u8,
    pub vk: u32,
    pub id: &'static str,
}

pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const WIN: u8 = 8;

static APP: OnceLock<AppHandle> = OnceLock::new();
static COMBOS: Mutex<Vec<Combo>> = Mutex::new(Vec::new());
static RUNNING: AtomicBool = AtomicBool::new(false);
/// The key of the combo that fired, until it is let go (no repeats while held).
static HELD: AtomicU32 = AtomicU32::new(0);

/// The virtual-key code for a key name as the settings store it ("KeyO", "F10", "Digit1",
/// "Numpad5"). `None` for keys the hook doesn't map; those stay normal hotkeys.
#[must_use]
pub fn vk_for(code: &str) -> Option<u32> {
    if let Some(letter) = code.strip_prefix("Key") {
        let c = letter.chars().next()?;
        return (letter.len() == 1 && c.is_ascii_alphabetic()).then(|| c.to_ascii_uppercase() as u32);
    }
    if let Some(d) = code.strip_prefix("Digit") {
        let n: u32 = d.parse().ok()?;
        return (n <= 9).then_some(0x30 + n);
    }
    if let Some(d) = code.strip_prefix("Numpad") {
        let n: u32 = d.parse().ok()?;
        return (n <= 9).then_some(0x60 + n);
    }
    if let Some(f) = code.strip_prefix('F') {
        let n: u32 = f.parse().ok()?;
        return (1..=24).contains(&n).then_some(0x70 + n - 1);
    }
    match code {
        "Home" => Some(0x24),
        "End" => Some(0x23),
        "PageUp" => Some(0x21),
        "PageDown" => Some(0x22),
        "Insert" => Some(0x2D),
        "Delete" => Some(0x2E),
        "Pause" => Some(0x13),
        "ScrollLock" => Some(0x91),
        _ => None,
    }
}

/// The combos the hook watches. An empty list makes it idle (hotkeys off, or recording a key).
pub fn set_combos(combos: Vec<Combo>) {
    *COMBOS.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = combos;
}

/// Starts the hook thread once. Returns false where it couldn't start.
pub fn start(app: &AppHandle, on_press: fn(&AppHandle, &str)) -> bool {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return true;
    }
    let _ = APP.set(app.clone());
    let _ = PRESS.set(on_press);
    imp::run()
}

static PRESS: OnceLock<fn(&AppHandle, &str)> = OnceLock::new();

/// Called from the hook for each key-down and key-up. Returns the action to run, if any.
fn on_key(vk: u32, down: bool, mods: u8) -> Option<&'static str> {
    if !down {
        if HELD.load(Ordering::Relaxed) == vk {
            HELD.store(0, Ordering::Relaxed);
        }
        return None;
    }
    if HELD.load(Ordering::Relaxed) == vk {
        return None; // key repeat
    }
    let combos = COMBOS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let hit = combos.iter().find(|c| c.vk == vk && c.mods == mods)?;
    HELD.store(vk, Ordering::Relaxed);
    Some(hit.id)
}

fn fire(id: &'static str) {
    if let (Some(app), Some(press)) = (APP.get(), PRESS.get()) {
        let app = app.clone();
        let press = *press;
        // Never do work inside the hook: Windows drops hooks that answer slowly.
        std::thread::spawn(move || press(&app, id));
    }
}

#[cfg(windows)]
mod imp {
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL,
        WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    use super::{fire, on_key, ALT, CTRL, SHIFT, WIN};

    fn pressed(vk: u16) -> bool {
        // SAFETY: reads the key state; no pointers.
        (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
    }

    unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            // SAFETY: for WH_KEYBOARD_LL with HC_ACTION, lparam points to a KBDLLHOOKSTRUCT.
            let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            let msg = wparam.0 as u32;
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            if down || up {
                let mut mods = 0;
                if pressed(VK_CONTROL.0) {
                    mods |= CTRL;
                }
                if pressed(VK_SHIFT.0) {
                    mods |= SHIFT;
                }
                if pressed(VK_MENU.0) {
                    mods |= ALT;
                }
                if pressed(VK_LWIN.0) || pressed(VK_RWIN.0) {
                    mods |= WIN;
                }
                if let Some(id) = on_key(info.vkCode, down, mods) {
                    fire(id);
                }
            }
        }
        // Always pass the key on unchanged.
        // SAFETY: forwards the same arguments to the next hook.
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    pub fn run() -> bool {
        std::thread::Builder::new()
            .name("key-hook".into())
            .spawn(|| {
                // SAFETY: installs our own hook procedure for this thread's message loop.
                let installed = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), None, 0) };
                if let Err(e) = installed {
                    eprintln!("[hotkeys] keyboard hook failed: {e}");
                    return;
                }
                let mut msg = MSG::default();
                // SAFETY: a plain message loop; the hook runs on this thread.
                while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {}
            })
            .is_ok()
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn run() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_names() {
        assert_eq!(vk_for("KeyO"), Some(0x4F));
        assert_eq!(vk_for("F10"), Some(0x79));
        assert_eq!(vk_for("Digit3"), Some(0x33));
        assert_eq!(vk_for("Numpad5"), Some(0x65));
        assert_eq!(vk_for("Backquote"), None);
    }

    #[test]
    fn fires_once_per_press() {
        set_combos(vec![Combo { mods: CTRL | SHIFT, vk: 0x4F, id: "interact" }]);
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT), Some("interact"));
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT), None, "held key repeats");
        assert_eq!(on_key(0x4F, false, CTRL | SHIFT), None);
        assert_eq!(on_key(0x4F, true, CTRL), None, "Shift missing");
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT), Some("interact"));
        set_combos(Vec::new());
    }
}
