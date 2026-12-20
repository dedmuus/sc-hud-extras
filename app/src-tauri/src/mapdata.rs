//! Star map places read from the player's own Data.p4k (read-only, with StarBreaker via the
//! `gamedata` crate), cached in the app's data folder and read again after a game patch.

use std::path::PathBuf;
use std::time::Duration;

use hud_core::{passphrase, starmap::StarMap};
use tauri::{AppHandle, Manager};

use crate::state::{lock, AppState};

/// How often to look for a patched Data.p4k.
const CHECK: Duration = Duration::from_secs(10 * 60);

pub fn start(app: AppHandle) {
    std::thread::Builder::new()
        .name("star-map".into())
        .spawn(move || {
            let mut loaded = String::new();
            loop {
                if let Some(p4k) = find_p4k(&app) {
                    match gamedata::build_stamp(&p4k) {
                        Ok(stamp) if stamp != loaded => match load(&app, &p4k, &stamp) {
                            Ok(map) => {
                                eprintln!("[star map] {} places", map.places.len());
                                lock(&app.state::<AppState>().hud).set_starmap(map);
                                loaded = stamp;
                            }
                            Err(e) => eprintln!("[star map] {e}"),
                        },
                        _ => {}
                    }
                }
                std::thread::sleep(CHECK);
            }
        })
        .expect("could not start the star map reader");
}

fn find_p4k(app: &AppHandle) -> Option<PathBuf> {
    passphrase::channel_roots(crate::logwatch::game_folder(app).as_deref())
        .into_iter()
        .map(|root| root.join("Data.p4k"))
        .find(|p| p.is_file())
}

/// The cached map when it matches this build, otherwise a fresh read of the game files.
fn load(app: &AppHandle, p4k: &std::path::Path, stamp: &str) -> Result<StarMap, String> {
    let cache = app.path().app_data_dir().map_err(|e| e.to_string())?.join("starmap.json");
    if let Ok(text) = std::fs::read_to_string(&cache) {
        if let Ok(map) = serde_json::from_str::<StarMap>(&text) {
            if map.build == stamp {
                return Ok(map);
            }
        }
    }
    let data = gamedata::extract(p4k).map_err(|e| e.to_string())?;
    let text = serde_json::to_string(&data).map_err(|e| e.to_string())?;
    if let Some(dir) = cache.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&cache, &text) {
        eprintln!("[star map] could not save the cache: {e}");
    }
    serde_json::from_str(&text).map_err(|e| e.to_string())
}
