// Release builds have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! SC HUD Extras: an unofficial Star Citizen HUD overlay on the game telemetry API.
//! The overlay never triggers game actions. Only the optional phone companion does, one per press
//! of a button by the player, through the telemetry API.
//!
//! `--mock` runs a fake game in-process with a scripted quantum travel scenario.

mod settings;
mod state;
mod telemetry;
mod ui;
mod logwatch;
mod companion;
mod keyhook;
mod mapdata;
mod prices;
mod updates;
mod watch;

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use hud_core::{passphrase, theme, HudSnapshot};
use settings::{HotkeyIssue, Settings, HOTKEY_ACTIONS};
use state::{lock, AppState};
use telemetry::LinkInfo;

/// Everything the overlay draws, polled about ten times a second.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HudPayload {
    hud: HudSnapshot,
    link: LinkInfo,
    interact: bool,
    hidden: bool,
    /// The theme colour, `#rrggbb`.
    color: String,
    alert_only: bool,
    minimal: bool,
    streamer: bool,
    game_running: bool,
    fullscreen_hint: bool,
    /// Which panels to show and how.
    vitals_mode: String,
    show_contract: bool,
    show_location: bool,
    show_perf: bool,
    arrival_banner: bool,
    arrival_style: String,
    show_notes: bool,
    hauling_mode: bool,
    hauling_auto: bool,
    /// Best trades from the terminal here (UEX), when turned on.
    trade: Option<hud_core::trade::TradeView>,
    uex_error: Option<String>,
}

#[tauri::command]
fn get_hud(state: tauri::State<'_, AppState>) -> HudPayload {
    hud_payload(&state)
}

/// The HUD for the overlay and the phone companion.
pub(crate) fn hud_payload(state: &AppState) -> HudPayload {
    let settings = lock(&state.settings).clone();
    let (follow_ship, ship_colors, alert_only, streamer) = (
        settings.follow_ship_color,
        settings.ship_colors,
        settings.alert_only,
        settings.streamer_mode,
    );
    let mut hud = {
        let mut core = lock(&state.hud);
        core.set_range_warn_percent(settings.range_warn_percent);
        core.set_vitals_low_percent(settings.vitals_low_percent);
        core.snapshot()
    };
    if let Some((used, total)) = lock(&state.ui).game_memory {
        hud.alerts.extend(hud_core::alerts::memory(used, total, settings.memory_warn_percent));
    }
    let overrides = ship_colors.into_iter().collect();
    let color = theme::color_for(hud.ship.as_ref(), follow_ship, &overrides);
    let (trade, uex_error) = if settings.uex_prices {
        let prices = lock(&state.prices);
        let trade = hud_core::trade::ideas_here(&prices.rows, &hud.location, 3)
            .map(|t| hud_core::trade::TradeView { fetched_ms: prices.fetched_ms, ..t });
        // Terminal names give the location away.
        (trade.filter(|_| !streamer), prices.error.clone())
    } else {
        (None, None)
    };
    if streamer {
        hud.redact();
    }
    let ui = lock(&state.ui);
    HudPayload {
        hud,
        link: lock(&state.link).clone(),
        interact: ui.interact,
        hidden: ui.hidden,
        color,
        alert_only,
        minimal: settings.minimal,
        streamer,
        game_running: ui.game_running || state.mock,
        fullscreen_hint: ui.fullscreen_hint,
        vitals_mode: settings.vitals_mode,
        show_contract: settings.show_contract,
        show_location: settings.show_location,
        show_perf: settings.show_perf,
        arrival_banner: settings.arrival_banner,
        arrival_style: settings.arrival_style,
        show_notes: settings.show_notes,
        hauling_mode: settings.hauling_mode,
        hauling_auto: settings.hauling_auto,
        trade,
        uex_error,
    }
}

#[tauri::command]
fn companion_info(state: tauri::State<'_, AppState>) -> companion::CompanionInfo {
    lock(&state.companion).info.clone()
}

#[tauri::command]
fn companion_new_pin(app: AppHandle) -> companion::CompanionInfo {
    companion::renew_pin(&app)
}

#[tauri::command]
fn companion_unpair_all(app: AppHandle) -> companion::CompanionInfo {
    companion::unpair_all(&app)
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
    ui::apply_capture(&app, settings.hide_from_capture);
    if let Err(message) = ui::apply_autostart(&app, settings.autostart) {
        issues.push(HotkeyIssue {
            id: String::new(),
            level: "warning",
            message,
        });
    }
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

/// The interact bar's Minimal button.
#[tauri::command]
fn toggle_minimal(app: AppHandle) {
    ui::toggle_setting(&app, |s| s.minimal = !s.minimal);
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

// Async: on Windows, building a window inside a synchronous command deadlocks WebView2 and
// leaves a blank window.
#[tauri::command]
async fn open_settings(app: AppHandle) {
    ui::open_settings(&app);
}

/// The recap window's data. The wallet balance appears only here.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct RecapPayload {
    /// The session still going (no recap yet), or the last finished one.
    live: bool,
    recap: Option<hud_core::session::Recap>,
    playtime: Option<hud_core::playtime::Playtime>,
    streamer: bool,
}

#[tauri::command]
fn get_recap(app: AppHandle, state: tauri::State<'_, AppState>) -> RecapPayload {
    let live = lock(&state.hud).session_recap();
    let last = lock(&state.last_recap).clone().or_else(|| logwatch::load_last(&app));
    let mut playtime = lock(&state.playtime).clone();
    // Add the session in progress, which the game's current log already partly covers.
    if let (Some(p), Some(r)) = (playtime.as_mut(), live.as_ref()) {
        p.total_ms = p.total_ms.max(r.played_ms);
    }
    RecapPayload {
        live: live.is_some(),
        recap: live.or(last),
        playtime,
        streamer: lock(&state.settings).streamer_mode,
    }
}

/// The hub's quick switches, applied and saved at once.
#[tauri::command]
fn quick_toggle(app: AppHandle, name: String) {
    match name.as_str() {
        "hidden" => ui::toggle_hidden(&app),
        "minimal" => ui::toggle_setting(&app, |s| s.minimal = !s.minimal),
        "alertOnly" => ui::toggle_setting(&app, |s| s.alert_only = !s.alert_only),
        "haulingMode" => ui::toggle_setting(&app, |s| s.hauling_mode = !s.hauling_mode),
        "showNotes" => ui::toggle_setting(&app, |s| s.show_notes = !s.show_notes),
        "streamerMode" => ui::toggle_setting(&app, |s| s.streamer_mode = !s.streamer_mode),
        "layout" => ui::set_interact(&app, true),
        "resetLayout" => {
            let _ = app.emit("layout-reset", ());
        }
        _ => {}
    }
}

#[tauri::command]
fn update_status(app: AppHandle) -> updates::UpdateStatus {
    updates::status(&app)
}

/// "Check now" in Settings: always the player's own click.
#[tauri::command]
async fn check_updates(app: AppHandle) -> updates::UpdateStatus {
    updates::check(&app).await
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    updates::install(&app).await
}

#[tauri::command]
async fn open_recap(app: AppHandle) {
    ui::open_recap(&app);
}

fn main() {
    let mock = std::env::args().any(|arg| arg == "--mock");
    // Opens the settings window at start (handy for development).
    // Opened by the player (Start menu, desktop): show the hub. Started with Windows: stay quiet.
    // Dev runs stay quiet too, so restarts while building don't pop it up.
    let open_settings_at_start = std::env::args().any(|arg| arg == "--settings")
        || (!cfg!(debug_assertions) && !std::env::args().any(|arg| arg == "--autostart"));

    tauri::Builder::default()
        // First: a second start hands over to the running overlay and opens its settings.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            ui::open_settings(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_hud,
            toggle_minimal,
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
            get_recap,
            open_recap,
            companion_info,
            companion_new_pin,
            companion_unpair_all,
            quick_toggle,
            update_status,
            check_updates,
            install_update,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let settings = settings::load(&handle);
            app.manage(AppState::new(mock, settings.clone()));
            app.manage(updates::Updates::default());
            ui::create_overlay(&handle)?;
            ui::create_tray(&handle, mock)?;
            for issue in ui::apply_hotkeys(&handle, &settings) {
                eprintln!("[hotkeys] {}", issue.message);
            }
            ui::apply_capture(&handle, settings.hide_from_capture);
            // Rewrites the start-with-Windows entry so it carries --autostart (older entries do not).
            if settings.autostart && !cfg!(debug_assertions) {
                let _ = ui::apply_autostart(&handle, true);
            }
            watch::start(handle.clone());
            logwatch::start(handle.clone());
            prices::start(handle.clone());
            mapdata::start(handle.clone());
            companion::start(handle.clone());
            if !mock {
                updates::start(handle.clone());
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
