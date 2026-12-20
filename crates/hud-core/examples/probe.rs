//! Test helper: reads the live telemetry stream the way the overlay does and writes the HUD
//! snapshot as one JSON line every 2 s, so an in-game test can be checked without screenshots.
//! Read-only: it only listens to the official telemetry API.
//!
//!     cargo run -p hud-core --example probe -- [seconds]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hud_core::HudCore;
use sc_telemetry_client::stream;

fn wall_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

#[tokio::main]
async fn main() {
    let seconds: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3600);
    let found = match hud_core::passphrase::lookup(None) {
        Ok(found) => found,
        Err(miss) => {
            eprintln!("No passphrase: {}", miss.describe());
            return;
        }
    };
    let (senders, mut receivers) = stream::channels();
    let task = stream::spawn(
        stream::Dial { addr: "127.0.0.1:2942".into(), passphrase: Some(found.passphrase), after_rejection: false, fast_until: None },
        senders,
    );
    let mut hud = HudCore::default();
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    let end = tokio::time::Instant::now() + Duration::from_secs(seconds);
    loop {
        tokio::select! {
            changed = receivers.frames.changed() => {
                if changed.is_err() { break; }
                if let Some(frame) = receivers.frames.borrow_and_update().clone() {
                    hud.absorb(&frame, wall_ms());
                }
            }
            _ = tick.tick() => {
                let status = format!("{:?}", *receivers.status.borrow());
                let snap = serde_json::to_value(hud.snapshot()).unwrap_or_default();
                println!("{}", serde_json::json!({ "t": wall_ms(), "status": status, "hud": snap }));
                if tokio::time::Instant::now() > end { break; }
            }
        }
    }
    task.abort();
}
