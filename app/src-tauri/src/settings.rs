//! Settings saved with tauri-plugin-store in `settings.json` (the user's app data folder).

use std::collections::BTreeMap;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
use tauri_plugin_store::StoreExt;

const STORE_FILE: &str = "settings.json";
const STORE_KEY: &str = "settings";

/// A hotkey action: its id, label and default binding.
pub struct HotkeyAction {
    pub id: &'static str,
    pub label: &'static str,
    pub default: &'static str,
    /// The default before 2026-12-20, so saved settings still on it move to the new one.
    pub old_default: &'static str,
}

/// Every action that has a hotkey. Defaults are the numpad keys 0-7 (Moose's choice). With the
/// keyboard hook on, the game doesn't receive them; check they don't clash with your binds.
pub const HOTKEY_ACTIONS: &[HotkeyAction] = &[
    HotkeyAction {
        id: "interact",
        old_default: "Ctrl+Shift+O",
        label: "Interact mode (free the mouse onto the overlay, press again to return it)",
        default: "Numpad0",
    },
    HotkeyAction {
        id: "hideAll",
        old_default: "Ctrl+Shift+F10",
        label: "Hide or show the whole overlay",
        default: "Numpad1",
    },
    HotkeyAction {
        id: "alertOnly",
        old_default: "Ctrl+Shift+F9",
        label: "Alert-only mode (show only warnings and alerts)",
        default: "Numpad3",
    },
    HotkeyAction {
        id: "streamer",
        old_default: "Ctrl+Shift+F8",
        label: "Streamer mode (hide location, money and names)",
        default: "Numpad7",
    },
    HotkeyAction {
        id: "minimal",
        old_default: "Ctrl+Shift+F4",
        label: "Minimal mode (every panel shrinks to its key values)",
        default: "Numpad2",
    },
    HotkeyAction {
        id: "hauling",
        old_default: "Ctrl+Shift+F5",
        label: "Hauling mode on or off",
        default: "Numpad4",
    },
    HotkeyAction {
        id: "notes",
        old_default: "Ctrl+Shift+F7",
        label: "Show or hide notes and checklists",
        default: "Numpad5",
    },
    HotkeyAction {
        id: "tickNote",
        old_default: "Ctrl+Shift+F6",
        label: "Tick the next checklist item",
        default: "Numpad6",
    },
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Action id to shortcut text, for example `"Ctrl+Shift+O"`.
    pub hotkeys: BTreeMap<String, String>,
    /// Used when the game profile has no passphrase. Stored in plain text in app data.
    pub manual_passphrase: String,
    /// The Star Citizen folder, used when the game isn't running and isn't in the default place.
    pub game_folder: String,
    /// Overall overlay opacity, 0.2..=1.
    pub opacity: f64,
    /// Tint the overlay with the ship's colour while seated.
    pub follow_ship_color: bool,
    /// Per-ship colour picks: ship class name to `#rrggbb`.
    pub ship_colors: BTreeMap<String, String>,
    /// Show only alerts and warnings.
    pub alert_only: bool,
    /// Every panel shrinks to its most useful values.
    pub minimal: bool,
    /// Watch the keyboard so hotkeys work while the game has focus (Moose approved, 2026-12-20).
    pub keyboard_hook: bool,
    /// The phone companion's web server on the home network.
    pub companion: bool,
    pub companion_port: u16,
    /// Hide location, balance and names.
    pub streamer_mode: bool,
    /// The notes and checklists panel, in every context.
    pub show_notes: bool,
    /// Hauling mode: the stop list for every accepted cargo contract.
    pub hauling_mode: bool,
    /// Show hauling mode by itself while a cargo contract is accepted.
    pub hauling_auto: bool,
    /// Commodity prices from UEX (uses the internet). Off until the player agrees.
    pub uex_prices: bool,
    /// Look for app updates on GitHub at start: "ask" (not decided yet), "on" or "off".
    pub update_check: String,
    /// Keep the overlay out of screenshots and recordings (Windows 10 2004 or later).
    pub hide_from_capture: bool,
    /// Start with Windows.
    pub autostart: bool,
    /// Show the overlay only while StarCitizen.exe runs.
    pub follow_game: bool,
    /// On-foot vitals strip: "off", "low" (only when something is low) or "always".
    pub vitals_mode: String,
    /// Fuel, quantum fuel and oxygen warnings at or below this percentage.
    pub range_warn_percent: f32,
    /// On-foot vitals (health, oxygen, food, drink) count as low at or below this percentage.
    pub vitals_low_percent: f32,
    /// Warn when Star Citizen uses this share of the PC's memory (percent, 0 = off).
    pub memory_warn_percent: f32,
    pub show_contract: bool,
    pub show_location: bool,
    /// Performance strip, when the game's debug-info telemetry option is on.
    pub show_perf: bool,
    /// One banner per arrival (quantum arrival or a new place).
    #[serde(alias = "showArrivalTitle")]
    pub arrival_banner: bool,
    /// "simple" (a plain "Arrived at" banner) or "cinematic" (a large title with planet · system).
    pub arrival_style: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkeys: default_hotkeys(),
            manual_passphrase: String::new(),
            game_folder: String::new(),
            opacity: 1.0,
            follow_ship_color: true,
            ship_colors: BTreeMap::new(),
            alert_only: false,
            minimal: false,
            keyboard_hook: true,
            companion: false,
            companion_port: 8787,
            streamer_mode: false,
            show_notes: false,
            hauling_mode: false,
            hauling_auto: false,
            uex_prices: false,
            update_check: "ask".into(),
            hide_from_capture: false,
            autostart: false,
            follow_game: true,
            vitals_mode: "low".into(),
            range_warn_percent: 40.0,
            vitals_low_percent: 40.0,
            memory_warn_percent: 75.0,
            show_contract: true,
            show_location: true,
            show_perf: true,
            arrival_banner: true,
            arrival_style: "cinematic".into(),
        }
    }
}

#[must_use]
pub fn default_hotkeys() -> BTreeMap<String, String> {
    HOTKEY_ACTIONS
        .iter()
        .map(|a| (a.id.to_owned(), a.default.to_owned()))
        .collect()
}

impl Settings {
    /// Fills in missing hotkeys and clamps values.
    pub(crate) fn normalized(mut self) -> Self {
        for action in HOTKEY_ACTIONS {
            let key = self
                .hotkeys
                .entry(action.id.to_owned())
                .or_insert_with(|| action.default.to_owned());
            // Moves hotkeys still on the old Ctrl+Shift defaults to the numpad defaults.
            if key.eq_ignore_ascii_case(action.old_default) {
                action.default.clone_into(key);
            }
        }
        self.hotkeys
            .retain(|id, _| HOTKEY_ACTIONS.iter().any(|a| a.id == id));
        self.ship_colors
            .retain(|ship, color| !ship.trim().is_empty() && hud_core::theme::is_hex_color(color));
        if self.companion_port < 1024 {
            self.companion_port = 8787;
        }
        if !matches!(self.update_check.as_str(), "ask" | "on" | "off") {
            self.update_check = "ask".into();
        }
        if !matches!(self.arrival_style.as_str(), "simple" | "cinematic") {
            self.arrival_style = "cinematic".into();
        }
        if !matches!(self.vitals_mode.as_str(), "off" | "low" | "always") {
            self.vitals_mode = "low".into();
        }
        self.range_warn_percent = if self.range_warn_percent.is_finite() {
            self.range_warn_percent.clamp(5.0, 90.0)
        } else {
            40.0
        };
        self.vitals_low_percent = if self.vitals_low_percent.is_finite() {
            self.vitals_low_percent.clamp(5.0, 95.0)
        } else {
            40.0
        };
        self.memory_warn_percent = if self.memory_warn_percent.is_finite() {
            self.memory_warn_percent.clamp(0.0, 100.0)
        } else {
            75.0
        };
        self.opacity = if self.opacity.is_finite() {
            self.opacity.clamp(0.2, 1.0)
        } else {
            1.0
        };
        self
    }
}

pub fn load<R: Runtime>(app: &AppHandle<R>) -> Settings {
    let stored = app
        .store(STORE_FILE)
        .ok()
        .and_then(|store| store.get(STORE_KEY))
        .and_then(|value| serde_json::from_value::<Settings>(value).ok())
        .unwrap_or_default();
    stored.normalized()
}

pub fn save<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Result<(), String> {
    let store = app.store(STORE_FILE).map_err(|e| e.to_string())?;
    let value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
    store.set(STORE_KEY, value);
    store.save().map_err(|e| e.to_string())
}

/// A problem with a hotkey, shown next to it in the settings window.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyIssue {
    pub id: String,
    /// `"error"` blocks saving; `"warning"` doesn't.
    pub level: &'static str,
    pub message: String,
}

/// Parses a shortcut such as `"Ctrl+Shift+O"`.
pub fn parse(text: &str) -> Option<Shortcut> {
    Shortcut::from_str(text.trim()).ok()
}

/// Checks every hotkey: valid, not used twice, not taken by Windows, has a modifier.
#[must_use]
pub fn check_hotkeys(hotkeys: &BTreeMap<String, String>) -> Vec<HotkeyIssue> {
    let mut issues = Vec::new();
    let mut seen: Vec<(String, Shortcut)> = Vec::new();
    for action in HOTKEY_ACTIONS {
        let id = action.id.to_owned();
        let text = hotkeys.get(action.id).map_or("", String::as_str);
        if text.trim().is_empty() {
            issues.push(HotkeyIssue {
                id,
                level: "error",
                message: "Set a shortcut.".into(),
            });
            continue;
        }
        let Some(shortcut) = parse(text) else {
            issues.push(HotkeyIssue {
                id,
                level: "error",
                message: format!("\"{text}\" isn't a shortcut this app understands."),
            });
            continue;
        };
        if let Some((other, _)) = seen.iter().find(|(_, s)| s.id() == shortcut.id()) {
            let label = HOTKEY_ACTIONS
                .iter()
                .find(|a| a.id == other)
                .map_or(other.as_str(), |a| a.label);
            issues.push(HotkeyIssue {
                id: id.clone(),
                level: "error",
                message: format!("Already used by: {label}."),
            });
        }
        if is_reserved(&shortcut) {
            issues.push(HotkeyIssue {
                id: id.clone(),
                level: "error",
                message: "Windows uses this shortcut.".into(),
            });
        } else if shortcut.mods.contains(Modifiers::SUPER) {
            issues.push(HotkeyIssue {
                id: id.clone(),
                level: "warning",
                message: "Windows key shortcuts are often taken by Windows.".into(),
            });
        }
        // Numpad keys alone are the defaults: the game just doesn't get them while the overlay runs.
        if (shortcut.mods - Modifiers::SHIFT).is_empty() && !shortcut.key.to_string().starts_with("Numpad") {
            issues.push(HotkeyIssue {
                id: id.clone(),
                level: "warning",
                message: "No Ctrl or Alt: the game will stop receiving this key.".into(),
            });
        }
        seen.push((id, shortcut));
    }
    issues
}

fn is_reserved(shortcut: &Shortcut) -> bool {
    let alt = Modifiers::ALT;
    let ctrl_alt = Modifiers::CONTROL | Modifiers::ALT;
    [
        (alt, Code::Tab),
        (alt, Code::F4),
        (alt | Modifiers::SHIFT, Code::Tab),
        (ctrl_alt, Code::Delete),
        (Modifiers::CONTROL | Modifiers::SHIFT, Code::Escape),
        (Modifiers::CONTROL, Code::Escape),
    ]
    .iter()
    .any(|(mods, key)| shortcut.mods == *mods && shortcut.key == *key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn the_defaults_parse_and_have_no_issues() {
        assert!(check_hotkeys(&default_hotkeys()).is_empty());
    }

    #[test]
    fn duplicates_and_reserved_and_invalid_are_errors() {
        let issues = check_hotkeys(&keys(&[("interact", "Ctrl+Shift+O"), ("hideAll", "ctrl+shift+o")]));
        assert!(issues
            .iter()
            .any(|i| i.id == "hideAll" && i.level == "error" && i.message.contains("Already used")));

        let issues = check_hotkeys(&keys(&[("interact", "Alt+F4"), ("hideAll", "Ctrl+Nope")]));
        assert!(issues.iter().any(|i| i.id == "interact" && i.level == "error"));
        assert!(issues.iter().any(|i| i.id == "hideAll" && i.level == "error"));
    }

    #[test]
    fn a_bare_key_is_a_warning() {
        let mut hotkeys = default_hotkeys();
        hotkeys.insert("interact".into(), "F7".into());
        let issues = check_hotkeys(&hotkeys);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].level, "warning");
    }

    #[test]
    fn old_settings_files_get_the_new_defaults() {
        let s: Settings = serde_json::from_str(r#"{"opacity":0.5}"#).unwrap();
        assert!(s.follow_ship_color && s.follow_game && !s.streamer_mode && !s.alert_only);
        assert_eq!(s.vitals_mode, "low");
        assert!((s.range_warn_percent - 40.0).abs() < f32::EPSILON);
    }

    #[test]
    fn stored_settings_are_normalized() {
        let s = Settings {
            hotkeys: keys(&[("unknown", "Ctrl+K")]),
            opacity: 5.0,
            ship_colors: keys(&[("DRAK_Cutlass_Black", "#ff0000"), ("ANVL_Arrow", "red"), (" ", "#00ff00")]),
            ..Settings::default()
        }
        .normalized();
        assert_eq!(s.hotkeys, default_hotkeys());
        assert_eq!(s.ship_colors, keys(&[("DRAK_Cutlass_Black", "#ff0000")]));
        assert!((s.opacity - 1.0).abs() < f64::EPSILON);
    }
}
