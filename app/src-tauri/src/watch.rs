//! Watches the game from the outside, every two seconds: is StarCitizen.exe running and how
//! much memory it uses (process list and its working-set statistic), and does Windows report an exclusive-fullscreen Direct3D app (a shell query). Nothing
//! here opens or reads the game process.

use std::time::Duration;

use sysinfo::{MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::{lock, AppState};
use crate::ui::OVERLAY;

const GAME_EXE: &str = "starcitizen.exe";
const INTERVAL: Duration = Duration::from_secs(2);

pub fn start(app: AppHandle) {
    std::thread::Builder::new()
        .name("game-watch".into())
        .spawn(move || run(&app))
        .expect("could not start the game watcher");
}

fn run(app: &AppHandle) {
    let mut system = match System::new_with_specifics(
        RefreshKind::nothing()
            .with_processes(ProcessRefreshKind::nothing().with_memory())
            .with_memory(MemoryRefreshKind::nothing().with_ram()),
    ) {
        Ok(system) => system,
        Err(e) => {
            eprintln!("[watch] can't read the process list: {e}");
            return;
        }
    };
    let mut shown: Option<bool> = None;
    loop {
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        let game = system
            .processes()
            .values()
            .find(|p| p.name().to_string_lossy().eq_ignore_ascii_case(GAME_EXE));
        let running = game.is_some();
        let memory = game.map(|p| (p.memory(), system.total_memory()));
        let state = app.state::<AppState>();
        let follow = lock(&state.settings).follow_game && !state.mock;
        let fullscreen = running && exclusive_fullscreen();
        let (changed, closed) = {
            let mut ui = lock(&state.ui);
            let before = (ui.game_running, ui.fullscreen_hint);
            let closed = ui.game_running && !running;
            ui.game_running = running;
            ui.game_memory = memory;
            // The hint stays until the game closes: while it holds, the overlay can't be seen.
            ui.fullscreen_hint = running && (ui.fullscreen_hint || fullscreen);
            (before != (ui.game_running, ui.fullscreen_hint), closed)
        };
        if closed {
            crate::logwatch::end_session(app);
        }
        if changed {
            let _ = app.emit("game-watch", ());
        }
        let show = !follow || running;
        if shown != Some(show) {
            if let Some(window) = app.get_webview_window(OVERLAY) {
                let _ = if show { window.show() } else { window.hide() };
            }
            shown = Some(show);
        }
        std::thread::sleep(INTERVAL);
    }
}

/// Windows reports a Direct3D app in exclusive fullscreen mode.
#[cfg(windows)]
fn exclusive_fullscreen() -> bool {
    use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
    // SAFETY: no arguments; returns the current notification state.
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN)
}

#[cfg(not(windows))]
fn exclusive_fullscreen() -> bool {
    false
}
