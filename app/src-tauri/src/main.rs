// Release builds have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! SC HUD Overlay: an unofficial Star Citizen HUD overlay on the game telemetry API.
//! Display only: it never triggers game actions.
//!
//! `--mock` runs a fake game in-process with a scripted quantum travel scenario.

mod settings;
mod state;
mod telemetry;
mod ui;

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use hud_core::{passphrase, HudSnapshot};
use settings::{HotkeyIssue, Settings, HOTKEY_ACTIONS};
use state::{lock, AppState};
use telemetry::LinkInfo;

/// Everything the overlay draws, polled about ten times a second.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HudPayload {
    hud: HudSnapshot,
    link: LinkInfo,
    interact: bool,
    hidden: bool,
}

#[tauri::command]
fn get_hud(state: tauri::State<'_, AppState>) -> HudPayload {
    let ui = lock(&state.ui);
    HudPayload {
        hud: lock(&state.hud).snapshot(),
        link: lock(&state.link).clone(),
        interact: ui.interact,
        hidden: ui.hidden,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HotkeyActionInfo {
    id: &'static str,
    label: &'static str,
    default: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsPayload {
    settings: Settings,
    actions: Vec<HotkeyActionInfo>,
}

#[tauri::command]
fn get_settings(state: tauri::State<'_, AppState>) -> SettingsPayload {
    SettingsPayload {
        settings: lock(&state.settings).clone(),
        actions: HOTKEY_ACTIONS
            .iter()
            .map(|a| HotkeyActionInfo {
                id: a.id,
                label: a.label,
                default: a.default,
            })
            .collect(),
    }
}

#[tauri::command]
fn check_hotkeys(hotkeys: std::collections::BTreeMap<String, String>) -> Vec<HotkeyIssue> {
    settings::check_hotkeys(&hotkeys)
}

/// Saves settings. Hotkey errors block the save; a hotkey that can't be registered is reported
/// after saving.
#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    settings: Settings,
) -> Result<Vec<HotkeyIssue>, Vec<HotkeyIssue>> {
    let issues = settings::check_hotkeys(&settings.hotkeys);
    if issues.iter().any(|i| i.level == "error") {
        return Err(issues);
    }
    let reconnect = {
        let mut current = lock(&state.settings);
        let changed = current.manual_passphrase != settings.manual_passphrase
            || current.game_folder != settings.game_folder;
        *current = settings.clone();
        changed
    };
    if let Err(e) = settings::save(&app, &settings) {
        return Err(vec![HotkeyIssue {
            id: String::new(),
            level: "error",
            message: format!("Couldn't save settings: {e}"),
        }]);
    }
    let mut issues = issues;
    issues.extend(ui::apply_hotkeys(&app, &settings));
    let _ = app.emit("settings-changed", &settings);
    if reconnect {
        state.reconnect.notify_one();
    }
    Ok(issues)
}

/// Saves the opacity straight away, so the slider previews on the overlay.
#[tauri::command]
fn set_opacity(app: AppHandle, state: tauri::State<'_, AppState>, opacity: f64) {
    let settings = {
        let mut current = lock(&state.settings);
        current.opacity = if opacity.is_finite() { opacity.clamp(0.2, 1.0) } else { 1.0 };
        current.clone()
    };
    let _ = settings::save(&app, &settings);
    let _ = app.emit("settings-changed", &settings);
}

#[tauri::command]
fn suspend_hotkeys(app: AppHandle) {
    ui::suspend_hotkeys(&app);
}

#[tauri::command]
fn resume_hotkeys(app: AppHandle, state: tauri::State<'_, AppState>) -> Vec<HotkeyIssue> {
    let settings = lock(&state.settings).clone();
    ui::apply_hotkeys(&app, &settings)
}

#[tauri::command]
fn set_interact(app: AppHandle, on: bool) {
    ui::set_interact(&app, on);
}

#[tauri::command]
fn reconnect(state: tauri::State<'_, AppState>) {
    state.reconnect.notify_one();
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileStatus {
    found: bool,
    message: String,
}

/// Whether the game profile holds a passphrase. Never returns the passphrase itself.
#[tauri::command]
async fn profile_passphrase_status(
    state: tauri::State<'_, AppState>,
    game_folder: Option<String>,
) -> Result<ProfileStatus, String> {
    let folder = game_folder.unwrap_or_else(|| lock(&state.settings).game_folder.clone());
    let result = tauri::async_runtime::spawn_blocking(move || {
        let folder = (!folder.trim().is_empty()).then(|| PathBuf::from(folder.trim()));
        passphrase::lookup(folder.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(match result {
        Ok(found) => ProfileStatus {
            found: true,
            message: format!(
                "Found in the game profile ({}). It's read again on every connect.",
                found.channel
            ),
        },
        Err(miss) => ProfileStatus {
            found: false,
            message: miss.describe().to_owned(),
        },
    })
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    ui::open_settings(&app);
}

fn main() {
    let mock = std::env::args().any(|arg| arg == "--mock");
    // Opens the settings window at start (handy for development).
    let open_settings_at_start = std::env::args().any(|arg| arg == "--settings");

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_hud,
            get_settings,
            check_hotkeys,
            save_settings,
            set_opacity,
            suspend_hotkeys,
            resume_hotkeys,
            set_interact,
            reconnect,
            profile_passphrase_status,
            open_settings,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let settings = settings::load(&handle);
            app.manage(AppState::new(mock, settings.clone()));
            ui::create_overlay(&handle)?;
            ui::create_tray(&handle, mock)?;
            for issue in ui::apply_hotkeys(&handle, &settings) {
                eprintln!("[hotkeys] {}", issue.message);
            }
            if open_settings_at_start {
                ui::open_settings(&handle);
            }
            telemetry::start(handle, mock);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the overlay");
}
