//! Shared state, managed by Tauri.

use std::sync::{Arc, Mutex};

use hud_core::HudCore;

use crate::{settings::Settings, telemetry::LinkInfo};

pub struct AppState {
    /// Running against the built-in mock game.
    pub mock: bool,
    pub hud: Mutex<HudCore>,
    pub link: Mutex<LinkInfo>,
    pub settings: Mutex<Settings>,
    pub ui: Mutex<UiState>,
    /// All-time playtime from the game's logs, once scanned.
    pub playtime: Mutex<Option<hud_core::playtime::Playtime>>,
    /// The session that ended last, for the recap window.
    pub last_recap: Mutex<Option<hud_core::session::Recap>>,
    /// UEX prices, while turned on.
    pub prices: Mutex<crate::prices::Prices>,
    /// The phone companion's server state and pairing.
    pub companion: Mutex<crate::companion::Companion>,
    /// Where the game is and the passphrase in use, for the phone companion's action calls.
    pub game_dial: Mutex<Option<(String, sc_telemetry_client::Passphrase)>>,
    /// Wakes the connection task: reconnect now (new passphrase, mock replay).
    pub reconnect: Arc<tokio::sync::Notify>,
}

#[derive(Debug, Default)]
pub struct UiState {
    /// The mouse is on the overlay.
    pub interact: bool,
    /// The hide-all hotkey cleared the screen.
    pub hidden: bool,
    /// The window that had focus before interact mode, given focus back after it.
    pub previous_foreground: isize,
    /// StarCitizen.exe is running.
    pub game_running: bool,
    /// StarCitizen.exe's process id while it runs.
    pub game_pid: Option<u32>,
    /// The game seems to run in exclusive fullscreen, which hides the overlay.
    pub fullscreen_hint: bool,
    /// Star Citizen's working set and the PC's total memory, in bytes.
    pub game_memory: Option<(u64, u64)>,
}

impl AppState {
    pub fn new(mock: bool, settings: Settings) -> Self {
        Self {
            mock,
            hud: Mutex::new(HudCore::default()),
            link: Mutex::new(LinkInfo::new(mock)),
            settings: Mutex::new(settings),
            ui: Mutex::new(UiState::default()),
            playtime: Mutex::new(None),
            last_recap: Mutex::new(None),
            prices: Mutex::new(crate::prices::Prices::default()),
            companion: Mutex::new(crate::companion::Companion::default()),
            game_dial: Mutex::new(None),
            reconnect: Arc::new(tokio::sync::Notify::new()),
        }
    }
}

/// Locks a mutex even if a panic poisoned it: every write replaces whole values.
pub fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
