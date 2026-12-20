//! UEX commodity prices (uexcorp.space), fetched only while the player has turned them on.
//! The only part of the app that uses the internet besides the phone companion's local network.

use std::time::Duration;

use hud_core::trade::{self, PriceRow};
use tauri::{AppHandle, Manager};

use crate::state::{lock, AppState};

const URL: &str = "https://api.uexcorp.uk/2.0/commodities_prices_all";
/// UEX updates hourly and caches for 30 minutes.
const REFRESH: Duration = Duration::from_secs(30 * 60);
const RETRY: Duration = Duration::from_secs(5 * 60);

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
    loop {
        let state = app.state::<AppState>();
        let (on, token) = {
            let s = lock(&state.settings);
            (s.uex_prices, s.uex_token.clone())
        };
        let now = crate::telemetry::wall_ms();
        if !on {
            next_ms = 0;
        } else if now >= next_ms {
            let result = fetch(&token);
            let mut prices = lock(&state.prices);
            match result {
                Ok(rows) => {
                    prices.rows = rows;
                    prices.fetched_ms = now;
                    prices.error = None;
                    next_ms = now + REFRESH.as_millis() as i64;
                }
                Err(e) => {
                    eprintln!("[uex] {e}");
                    prices.error = Some(e);
                    next_ms = now + RETRY.as_millis() as i64;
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
    let mut request = agent.get(URL).header("Accept", "application/json");
    if !token.trim().is_empty() {
        request = request.header("Authorization", &format!("Bearer {}", token.trim()));
    }
    let body = request
        .call()
        .map_err(|e| format!("UEX request failed: {e}"))?
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("UEX answer unreadable: {e}"))?;
    trade::parse(&body).map_err(|status| format!("UEX said: {status}"))
}
