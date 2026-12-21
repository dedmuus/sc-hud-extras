//! Follows the game's Game.log (read only) and feeds its lines to the HUD, and keeps the
//! session log: each finished session is saved as JSON in the app's data folder.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hud_core::{gamelog, passphrase, playtime, scenario, session::Recap};
use tauri::{AppHandle, Manager};

use crate::state::{lock, AppState};

const INTERVAL: Duration = Duration::from_secs(1);

pub fn start(app: AppHandle) {
    let scan = app.clone();
    std::thread::Builder::new()
        .name("playtime".into())
        .spawn(move || refresh_playtime(&scan))
        .expect("could not start the playtime scan");
    std::thread::Builder::new()
        .name("game-log".into())
        .spawn(move || {
            if app.state::<AppState>().mock {
                run_mock(&app);
            } else {
                run(&app);
            }
        })
        .expect("could not start the game-log reader");
}

pub(crate) fn game_folder(app: &AppHandle) -> Option<PathBuf> {
    let folder = lock(&app.state::<AppState>().settings).game_folder.clone();
    (!folder.is_empty()).then(|| PathBuf::from(folder))
}

fn channel_root(app: &AppHandle) -> Option<PathBuf> {
    passphrase::channel_roots(game_folder(app).as_deref())
        .into_iter()
        .find(|root| gamelog::log_path(root).is_file())
}

/// Adds up playtime from the game's logs, in the background (a few thousand small reads).
pub fn refresh_playtime(app: &AppHandle) {
    let found = channel_root(app).map(|root| playtime::scan(&root));
    *lock(&app.state::<AppState>().playtime) = found;
}

fn run(app: &AppHandle) {
    let mut tail: Option<gamelog::LogTail> = None;
    loop {
        if let Some(root) = channel_root(app) {
            let path = gamelog::log_path(&root);
            if tail.as_ref().is_none_or(|t| t.path() != path) {
                tail = Some(gamelog::LogTail::new(path));
            }
        }
        if let Some(t) = tail.as_mut() {
            match t.poll() {
                Ok((lines, _)) => feed(app, &lines),
                Err(e) => eprintln!("[game-log] {e}"),
            }
        }
        std::thread::sleep(INTERVAL);
    }
}

/// The mock game: plays the scenario's log lines in step with its frames.
fn run_mock(app: &AppHandle) {
    let lines = scenario::log_lines();
    let mut last = -1;
    loop {
        let now = lock(&app.state::<AppState>().hud).snapshot().game_time_ms;
        let t = (now - scenario::START_MS) / 1000;
        if t < last {
            last = -1;
        }
        let due: Vec<String> = lines
            .iter()
            .filter(|(s, _)| *s > last && *s <= t)
            .map(|(_, line)| line.clone())
            .collect();
        feed(app, &due);
        last = t;
        std::thread::sleep(INTERVAL / 4);
    }
}

fn feed(app: &AppHandle, lines: &[String]) {
    let parsed: Vec<_> = lines.iter().filter_map(|l| gamelog::parse(l)).collect();
    if parsed.is_empty() {
        return;
    }
    let state = app.state::<AppState>();
    let mut hud = lock(&state.hud);
    for line in &parsed {
        hud.log_line(line);
    }
}

fn sessions_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join("sessions"))
}

/// The game closed: ends the session, saves it and shows the recap.
pub fn end_session(app: &AppHandle) {
    let state = app.state::<AppState>();
    // The mock game is for testing: never saved or counted in playtime.
    if state.mock {
        return;
    }
    let Some(recap) = lock(&state.hud).finish_session() else {
        return;
    };
    if recap.played_ms < 60_000 {
        return;
    }
    if let Some(dir) = sessions_dir(app) {
        if let Err(e) = save(&dir, &recap) {
            eprintln!("[session] could not save: {e}");
        }
    }
    *lock(&state.last_recap) = Some(recap);
    refresh_playtime(app);
    crate::ui::open_recap(app);
}

fn save(dir: &Path, recap: &Recap) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(recap).map_err(std::io::Error::other)?;
    std::fs::write(dir.join(format!("session-{}.json", recap.started_ms)), json)
}

/// The newest saved session.
pub fn load_last(app: &AppHandle) -> Option<Recap> {
    let dir = sessions_dir(app)?;
    let newest = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .max()?;
    serde_json::from_str(&std::fs::read_to_string(newest).ok()?).ok()
}
