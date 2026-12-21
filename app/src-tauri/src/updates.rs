//! App updates from the project's GitHub releases (Tauri updater: signed `latest.json`).
//!
//! Contacts GitHub only when the player allows it: a check a little after start when the
//! setting is "on", and "Check now" in Settings. Installing is always the player's click,
//! never automatic, so it can't happen in the middle of a fight.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{menu::MenuItem, AppHandle, Manager, Wry};
use tauri_plugin_updater::UpdaterExt;

use crate::state::{lock, AppState};

/// Wait this long after start before the automatic check, so it doesn't slow the start.
const START_DELAY: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub current: String,
    pub checking: bool,
    pub installing: bool,
    /// A newer version, once a check found one.
    pub available: Option<String>,
    pub notes: Option<String>,
    /// The last check found nothing newer.
    pub up_to_date: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Updates {
    status: Mutex<UpdateStatus>,
    /// The tray item that says "Check for updates…" or "Update to x.y.z…".
    tray_item: Mutex<Option<MenuItem<Wry>>>,
}

impl Updates {
    pub fn set_tray_item(&self, item: MenuItem<Wry>) {
        *lock(&self.tray_item) = Some(item);
    }
}

pub fn status(app: &AppHandle) -> UpdateStatus {
    let mut s = lock(&app.state::<Updates>().status).clone();
    s.current = app.package_info().version.to_string();
    s
}

/// The automatic check after start, when the player turned it on.
pub fn start(app: AppHandle) {
    if lock(&app.state::<AppState>().settings).update_check != "on" {
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(START_DELAY).await;
        check(&app).await;
    });
}

/// Asks GitHub for a newer version and remembers the answer.
pub async fn check(app: &AppHandle) -> UpdateStatus {
    let updates = app.state::<Updates>();
    {
        let mut s = lock(&updates.status);
        if s.checking || s.installing {
            drop(s);
            return status(app);
        }
        s.checking = true;
        s.error = None;
    }
    let result = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    {
        let mut s = lock(&updates.status);
        s.checking = false;
        match result {
            Ok(Some(update)) => {
                s.available = Some(update.version.clone());
                s.notes = update.body.clone();
                s.up_to_date = false;
            }
            Ok(None) => {
                s.available = None;
                s.notes = None;
                s.up_to_date = true;
            }
            Err(e) => s.error = Some(friendly(&e)),
        }
    }
    show_in_tray(app);
    status(app)
}

/// Downloads the update, checks its signature, installs it and restarts the app.
pub async fn install(app: &AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    {
        let mut s = lock(&updates.status);
        if s.installing {
            return Ok(());
        }
        s.installing = true;
        s.error = None;
    }
    let result = async {
        let update = app.updater()?.check().await?;
        let Some(update) = update else { return Ok(false) };
        update.download_and_install(|_, _| {}, || {}).await?;
        Ok::<bool, tauri_plugin_updater::Error>(true)
    }
    .await;
    match result {
        Ok(true) => app.restart(),
        Ok(false) => {
            let mut s = lock(&updates.status);
            s.installing = false;
            s.available = None;
            s.up_to_date = true;
            Ok(())
        }
        Err(e) => {
            let msg = friendly(&e);
            let mut s = lock(&updates.status);
            s.installing = false;
            s.error = Some(msg.clone());
            Err(msg)
        }
    }
}

fn show_in_tray(app: &AppHandle) {
    let available = lock(&app.state::<Updates>().status).available.clone();
    if let Some(item) = lock(&app.state::<Updates>().tray_item).as_ref() {
        let text = available.as_ref().map_or_else(|| "Check for updates…".to_owned(), |v| format!("Update to {v}…"));
        let _ = item.set_text(text);
    }
    if let Some(tray) = app.tray_by_id("main") {
        let tip = available.map_or_else(
            || "SC HUD Extras (unofficial)".to_owned(),
            |v| format!("SC HUD Extras (unofficial) · update {v} available"),
        );
        let _ = tray.set_tooltip(Some(tip));
    }
}

fn friendly(e: &tauri_plugin_updater::Error) -> String {
    format!("Couldn't check for updates ({e}). Try again later.")
}
