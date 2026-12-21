//! Watches the game from the outside, every two seconds: is StarCitizen.exe running and how
//! much memory it uses (process list and its working-set statistic). Nothing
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
        let (changed, closed) = {
            let mut ui = lock(&state.ui);
            let before = ui.game_running;
            let closed = ui.game_running && !running;
            ui.game_running = running;
            ui.game_pid = game.map(|p| p.pid().as_u32());
            ui.game_memory = memory;
            // No fullscreen warning: Windows reports "Direct3D fullscreen" for the game even when
            // the overlay shows fine over it, so the check gave false alarms.
            ui.fullscreen_hint = false;
            (before != ui.game_running, closed)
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
