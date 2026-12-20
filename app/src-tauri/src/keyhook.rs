//! Overlay hotkeys that work while Star Citizen has focus.
//!
//! The game blocks normal app hotkeys (`RegisterHotKey`) while it is in front, so the overlay
//! watches the keyboard with a Windows low-level keyboard hook, as Discord push-to-talk and OBS
//! do. Approved by Moose on 2026-12-20; it can be switched off in Settings.
//!
//! It only compares key presses with our own combos. Our combos are kept from the game (so
//! Numpad 0 doesn't also do something in game); every other key is passed on unchanged.
//! Nothing is sent or injected, and the game process is never touched.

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
/// When the held key last went down or repeated (hook time, ms). Repeats arrive every ~30 ms;
/// a longer gap means the release was missed (focus moved), so the next press counts again.
static HELD_AT: AtomicU32 = AtomicU32::new(0);
const REPEAT_GAP_MS: u32 = 500;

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
    eprintln!("[hotkeys] hook watches {} keys", combos.len());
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

/// What the hook does with one key event.
#[derive(Debug, PartialEq, Eq)]
enum Key {
    /// Not ours: pass it on.
    Pass,
    /// Ours (a repeat or the release): keep it from the game.
    Eat,
    /// Ours, first press: run the action and keep it from the game.
    Fire(&'static str),
}

/// Called from the hook for each key-down and key-up.
fn on_key(vk: u32, down: bool, mods: u8, time_ms: u32) -> Key {
    let held = HELD.load(Ordering::Relaxed);
    if !down {
        if held == vk {
            HELD.store(0, Ordering::Relaxed);
            return Key::Eat;
        }
        return Key::Pass;
    }
    if held == vk && time_ms.wrapping_sub(HELD_AT.load(Ordering::Relaxed)) < REPEAT_GAP_MS {
        HELD_AT.store(time_ms, Ordering::Relaxed);
        return Key::Eat; // key repeat
    }
    let combos = COMBOS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match combos.iter().find(|c| c.vk == vk && c.mods == mods) {
        Some(hit) => {
            HELD.store(vk, Ordering::Relaxed);
            HELD_AT.store(time_ms, Ordering::Relaxed);
            Key::Fire(hit.id)
        }
        None => Key::Pass,
    }
}

/// With NumLock off the numpad digits arrive as Insert, End, arrows and so on. They keep their
/// scan code and aren't "extended" (the separate navigation keys are), so map them back.
fn numpad_digit(scan: u32, extended: bool) -> Option<u32> {
    if extended {
        return None;
    }
    let n = match scan {
        0x52 => 0,
        0x4F => 1,
        0x50 => 2,
        0x51 => 3,
        0x4B => 4,
        0x4C => 5,
        0x4D => 6,
        0x47 => 7,
        0x48 => 8,
        0x49 => 9,
        _ => return None,
    };
    Some(0x60 + n)
}

fn fire(id: &'static str) {
    if let (Some(app), Some(press)) = (APP.get(), PRESS.get()) {
        let app = app.clone();
        let press = *press;
        // Never do work inside the hook (Windows drops hooks that answer slowly), and change
        // windows on the main thread so the window library sees every change in order.
        let target = app.clone();
        eprintln!("[hotkeys] {id}");
        let _ = app.run_on_main_thread(move || press(&target, id));
    }
}

#[cfg(windows)]
mod imp {
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, MSG, WH_KEYBOARD_LL,
        WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    use super::{fire, numpad_digit, on_key, Key, ALT, CTRL, SHIFT, WIN};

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
                let extended = info.flags.0 & LLKHF_EXTENDED.0 != 0;
                let vk = numpad_digit(info.scanCode, extended).unwrap_or(info.vkCode);
                match on_key(vk, down, mods, info.time) {
                    Key::Pass => {}
                    Key::Eat => return LRESULT(1),
                    Key::Fire(id) => {
                        fire(id);
                        return LRESULT(1);
                    }
                }
            }
        }
        // Not ours: pass the key on unchanged.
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
                eprintln!("[hotkeys] keyboard hook installed");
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
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT, 1000), Key::Fire("interact"));
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT, 1030), Key::Eat, "held key repeats");
        assert_eq!(on_key(0x4F, false, CTRL | SHIFT, 1100), Key::Eat, "release kept from the game");
        assert_eq!(on_key(0x4F, true, CTRL, 1200), Key::Pass, "Shift missing");
        assert_eq!(on_key(0x41, true, 0, 1300), Key::Pass);
        // The release went missing (focus moved to the overlay): the next press still counts.
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT, 2000), Key::Fire("interact"));
        assert_eq!(on_key(0x4F, true, CTRL | SHIFT, 5000), Key::Fire("interact"));
        set_combos(Vec::new());
    }

    #[test]
    fn numpad_with_numlock_off() {
        assert_eq!(numpad_digit(0x52, false), Some(0x60), "Insert from Numpad 0");
        assert_eq!(numpad_digit(0x4F, false), Some(0x61), "End from Numpad 1");
        assert_eq!(numpad_digit(0x52, true), None, "the real Insert key");
    }
}

#[cfg(test)]
mod parse_check {
    #[test]
    fn defaults_are_the_numpad_and_old_ones_move() {
        use crate::settings::{Settings, HOTKEY_ACTIONS};
        assert!(HOTKEY_ACTIONS.iter().all(|a| a.default.starts_with("Numpad") && a.old_default.starts_with("Ctrl+Shift")));
        let mut old = Settings::default();
        old.hotkeys.insert("interact".into(), "Ctrl+Shift+O".into());
        old.hotkeys.insert("hideAll".into(), "Alt+H".into());
        let s = old.normalized();
        assert_eq!(s.hotkeys["interact"], "Numpad0");
        assert_eq!(s.hotkeys["hideAll"], "Alt+H", "a key the user chose stays");
    }

    #[test]
    fn numpad_parses() {
        let s = crate::settings::parse("Numpad0").expect("parses");
        assert_eq!(super::vk_for(&s.key.to_string()), Some(0x60), "{}", s.key);
    }
}
