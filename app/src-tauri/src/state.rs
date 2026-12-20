//! Shared state, managed by Tauri.

use std::sync::{Arc, Mutex};

use hud_core::HudCore;

use crate::{settings::Settings, telemetry::LinkInfo};

pub struct AppState {
    pub hud: Mutex<HudCore>,
    pub link: Mutex<LinkInfo>,
    pub settings: Mutex<Settings>,
    pub ui: Mutex<UiState>,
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
}

impl AppState {
    pub fn new(mock: bool, settings: Settings) -> Self {
        Self {
            hud: Mutex::new(HudCore::default()),
            link: Mutex::new(LinkInfo::new(mock)),
            settings: Mutex::new(settings),
            ui: Mutex::new(UiState::default()),
            reconnect: Arc::new(tokio::sync::Notify::new()),
        }
    }
}

/// Locks a mutex even if a panic poisoned it: every write replaces whole values.
pub fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
