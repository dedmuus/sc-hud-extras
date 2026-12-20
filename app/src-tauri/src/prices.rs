//! UEX commodity prices (uexcorp.space), fetched only while the player has turned them on.
//! The only part of the app that uses the internet besides the phone companion's local network.

use std::time::Duration;

use hud_core::trade::{self, PriceRow};
use tauri::{AppHandle, Manager};

use crate::state::{lock, AppState};

const URL: &str = "https://api.uexcorp.uk/2.0/commodities_prices_all";
/// UEX updates hourly and caches for 30 minutes.
const REFRESH: Duration = Duration::from_secs(30 * 60);
/// First wait after a failure; it doubles on each failure in a row, up to REFRESH. All players
/// share the app's UEX quota (120 requests a minute), so failures must not hammer it.
const RETRY: Duration = Duration::from_secs(5 * 60);
/// Built in from app/src-tauri/uex-token.txt (see build.rs). Empty in builds without one.
const APP_TOKEN: &str = env!("UEX_APP_TOKEN");

#[derive(Debug, Default)]
pub struct Prices {
    pub rows: Vec<PriceRow>,
    pub fetched_ms: i64,
    pub error: Option<String>,
}

pub fn start(app: AppHandle) {
    std::thread::Builder::new()
        .name("uex-prices".into())
        .spawn(move || run(&app))
        .expect("could not start the price fetcher");
}

fn run(app: &AppHandle) {
    let mut next_ms = 0i64;
    let mut retry = RETRY;
    loop {
        let state = app.state::<AppState>();
        let on = lock(&state.settings).uex_prices;
        let now = crate::telemetry::wall_ms();
        if !on {
            next_ms = 0;
        } else if now >= next_ms {
            let result = if APP_TOKEN.is_empty() {
                Err("This copy of the app was built without a UEX token.".to_owned())
            } else {
                fetch(APP_TOKEN)
            };
            let mut prices = lock(&state.prices);
            match result {
                Ok(rows) => {
                    prices.rows = rows;
                    prices.fetched_ms = now;
                    prices.error = None;
                    next_ms = now + REFRESH.as_millis() as i64;
                    retry = RETRY;
                }
                Err(e) => {
                    eprintln!("[uex] {e}");
                    prices.error = Some(e);
                    next_ms = now + retry.as_millis() as i64;
                    retry = (retry * 2).min(REFRESH);
                }
            }
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

fn fetch(token: &str) -> Result<Vec<PriceRow>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let body = agent
        .get(URL)
        .header("Accept", "application/json")
        .header("Authorization", &format!("Bearer {token}"))
        // Lets the token be locked to this app's version at uexcorp.space/api/apps.
        .header("X-Client-Version", env!("CARGO_PKG_VERSION"))
        .call()
        .map_err(|e| format!("UEX request failed: {e}"))?
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("UEX answer unreadable: {e}"))?;
    trade::parse(&body).map_err(|status| format!("UEX said: {status}"))
}
