//! The game connection: find the passphrase, connect, feed frames to `HudCore`, reconnect.
//!
//! The passphrase is read again from the game profile before every connect, so a passphrase
//! changed in the game is picked up without restarting the overlay. The manual passphrase from
//! settings is the fallback. With `--mock`, a fake game runs in this process instead.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hud_core::{passphrase, scenario, HudCore};
use sc_telemetry_client::{stream, ConnectionStatus, Passphrase};
use sc_telemetry_mock::MockServer;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::state::AppState;

/// Where the game serves telemetry by default.
pub const GAME_ADDR: &str = "127.0.0.1:2942";
const MOCK_PASSPHRASE: &str = "mock";
const RETRY_MIN: Duration = Duration::from_secs(2);
const RETRY_MAX: Duration = Duration::from_secs(10);
const NO_PASSPHRASE_RETRY: Duration = Duration::from_secs(5);

/// The connection as the UI sees it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkInfo {
    /// `no_passphrase`, `connecting`, `connected`, `disconnected` or `unauthenticated`.
    pub status: &'static str,
    /// A sentence explaining the status, if useful.
    pub detail: Option<String>,
    /// Where the passphrase came from: `profile (LIVE)`, `manual` or `mock`.
    pub source: Option<String>,
    pub mock: bool,
}

impl LinkInfo {
    pub fn new(mock: bool) -> Self {
        Self {
            status: "disconnected",
            detail: None,
            source: None,
            mock,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Profile,
    Manual,
    Mock,
}

enum Ended {
    Rejected,
    Dropped,
    Reconnect,
}

pub fn wall_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Starts the connection task.
pub fn start(app: AppHandle, mock: bool) {
    tauri::async_runtime::spawn(async move { run(app, mock).await });
}

fn set_link(app: &AppHandle, status: &'static str, detail: Option<String>, source: Option<String>) {
    let state = app.state::<AppState>();
    let mut link = state.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    link.status = status;
    link.detail = detail;
    if source.is_some() || status == "no_passphrase" {
        link.source = source;
    }
}

async fn run(app: AppHandle, mock: bool) {
    let state = app.state::<AppState>();
    let reconnect = Arc::clone(&state.reconnect);

    let mock_server = if mock {
        Some(
            MockServer::builder()
                .frames(scenario::quantum_seat_leave())
                .interval(Duration::from_millis(scenario::FRAME_MS.unsigned_abs()))
                .passphrase(MOCK_PASSPHRASE)
                .start()
                .await,
        )
    } else {
        None
    };
    let addr = mock_server
        .as_ref()
        .map_or_else(|| GAME_ADDR.to_owned(), |m| m.addr().to_string());

    let mut after_rejection = false;
    let mut rejected_source: Option<Source> = None;
    let mut retry = RETRY_MIN;

    loop {
        let resolved = resolve(&app, mock, rejected_source).await;
        let (passphrase, source, label) = match resolved {
            Ok(found) => found,
            Err(detail) => {
                set_link(&app, "no_passphrase", Some(detail), None);
                tokio::select! {
                    () = tokio::time::sleep(NO_PASSPHRASE_RETRY) => {}
                    () = reconnect.notified() => {}
                }
                continue;
            }
        };

        if mock {
            // Each new stream replays the scenario from the start.
            *state.hud.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
                HudCore::default();
        }
        *state.game_dial.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
            Some((addr.clone(), passphrase.clone()));
        set_link(&app, "connecting", None, Some(label));

        let (senders, receivers) = stream::channels();
        let task = stream::spawn(
            stream::Dial {
                addr: addr.clone(),
                passphrase: Some(passphrase),
                after_rejection,
                fast_until: None,
            },
            senders,
        );
        after_rejection = false;

        let ended = pump(&app, receivers, &reconnect).await;
        task.abort();
        state
            .hud
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .disconnected();

        let wait = match ended {
            Ended::Rejected => {
                after_rejection = true;
                rejected_source = Some(source);
                set_link(
                    &app,
                    "unauthenticated",
                    Some(sc_telemetry_client::PASSPHRASE_HINT.to_owned()),
                    None,
                );
                NO_PASSPHRASE_RETRY
            }
            Ended::Dropped => {
                let wait = retry;
                retry = (retry * 2).min(RETRY_MAX);
                wait
            }
            Ended::Reconnect => {
                retry = RETRY_MIN;
                rejected_source = None;
                Duration::ZERO
            }
        };
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = reconnect.notified() => { rejected_source = None; retry = RETRY_MIN; }
        }
    }
}

/// Reads the passphrase: mock, else the game profile, else the manual one from settings.
/// After the game rejected the profile passphrase, the manual one goes first.
async fn resolve(
    app: &AppHandle,
    mock: bool,
    rejected: Option<Source>,
) -> Result<(Passphrase, Source, String), String> {
    if mock {
        let pass = Passphrase::parse(MOCK_PASSPHRASE)
            .ok()
            .flatten()
            .ok_or("mock passphrase")?;
        return Ok((pass, Source::Mock, "mock".to_owned()));
    }
    let (manual, folder) = {
        let state = app.state::<AppState>();
        let settings = state.settings.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (settings.manual_passphrase.clone(), settings.game_folder.clone())
    };
    let manual = match Passphrase::parse(&manual) {
        Ok(found) => found,
        Err(e) => return Err(format!("The manual passphrase in Settings isn't valid: {e}.")),
    };
    let profile = tokio::task::spawn_blocking(move || {
        let folder = (!folder.trim().is_empty()).then(|| PathBuf::from(folder.trim()));
        passphrase::lookup(folder.as_deref())
    })
    .await
    .unwrap_or(Err(passphrase::Miss::NoGame));

    match (profile, manual) {
        (Ok(found), Some(manual)) if rejected == Some(Source::Profile) => {
            let _ = found;
            Ok((manual, Source::Manual, "manual".to_owned()))
        }
        (Ok(found), _) => Ok((
            found.passphrase,
            Source::Profile,
            format!("game profile ({})", found.channel),
        )),
        (Err(_), Some(manual)) => Ok((manual, Source::Manual, "manual".to_owned())),
        (Err(miss), None) => Err(format!(
            "{} Or paste the passphrase in Settings.",
            miss.describe()
        )),
    }
}

/// Streams frames into the HUD until the session ends.
async fn pump(
    app: &AppHandle,
    mut receivers: stream::Receivers,
    reconnect: &tokio::sync::Notify,
) -> Ended {
    let state = app.state::<AppState>();
    loop {
        tokio::select! {
            changed = receivers.frames.changed() => {
                if changed.is_err() {
                    return Ended::Dropped;
                }
                let frame = receivers.frames.borrow_and_update().clone();
                if let Some(frame) = frame {
                    state
                        .hud
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .absorb(&frame, wall_ms());
                }
            }
            changed = receivers.status.changed() => {
                if changed.is_err() {
                    return Ended::Dropped;
                }
                let status = receivers.status.borrow_and_update().clone();
                match status {
                    ConnectionStatus::Connected => set_link(app, "connected", None, None),
                    ConnectionStatus::Connecting | ConnectionStatus::Stale => {}
                    ConnectionStatus::Unauthenticated => return Ended::Rejected,
                    ConnectionStatus::Disconnected { last_error } => {
                        set_link(
                            app,
                            "disconnected",
                            Some(last_error.map_or_else(
                                || "The game closed the connection.".to_owned(),
                                |_| "Game not reachable. Is Star Citizen running with Game Telemetry = Yes?".to_owned(),
                            )),
                            None,
                        );
                        return Ended::Dropped;
                    }
                }
            }
            () = reconnect.notified() => return Ended::Reconnect,
        }
    }
}
