//! Phone companion (off by default): a small web server on the home network that serves the
//! same HUD to a phone or tablet, paired by QR code and PIN.
//!
//! It is the only place with game action buttons. Each action is one press by the player on the
//! phone, sent through the official telemetry API (`TriggerGameAction`), limited to the game's
//! own allowlist and rate-limited here. Nothing is ever sent on a timer or in a sequence.

use std::collections::VecDeque;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_store::StoreExt;

use crate::state::{lock, AppState};

const STORE_FILE: &str = "settings.json";
const STORE_KEY: &str = "companion";
/// Failed PIN tries before pairing locks for a minute.
const MAX_PIN_FAILS: u32 = 5;
const PIN_LOCK: Duration = Duration::from_secs(60);
/// A QR code's pairing key works once, for this long; then the page shows a fresh code.
const QR_KEY_LIFE: Duration = Duration::from_secs(10 * 60);
/// At most one action every 300 ms, and 30 a minute.
const ACTION_GAP: Duration = Duration::from_millis(300);
const ACTIONS_PER_MINUTE: usize = 30;
/// The game clamps holds to 10 s.
const MAX_HOLD_MS: u32 = 10_000;

/// The pairing secrets, kept apart from the settings the settings window saves.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pairing {
    pub pin: String,
    /// Tokens of paired phones.
    pub tokens: Vec<String>,
}

/// What the settings window shows.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionInfo {
    pub running: bool,
    pub url: Option<String>,
    pub qr_svg: Option<String>,
    pub pin: String,
    pub paired: usize,
    pub error: Option<String>,
    /// Other home-network addresses to try when the QR code's doesn't load.
    pub other_urls: Vec<String>,
    /// A VPN adapter is active; it can block phones on the home network.
    pub vpn: bool,
}

#[derive(Default)]
pub struct Companion {
    pub info: CompanionInfo,
    pairing: Pairing,
    pin_fails: u32,
    /// One-time key inside the QR code: scanning it pairs the phone without the PIN.
    qr_key: Option<(String, Instant)>,
    locked_until: Option<Instant>,
    recent_actions: VecDeque<Instant>,
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    // The OS random source; it doesn't fail on Windows.
    getrandom::fill(&mut buf).expect("OS random source");
    buf
}

fn new_pin() -> String {
    let n = u32::from_le_bytes(random_bytes::<4>()) % 1_000_000;
    format!("{n:06}")
}

fn new_token() -> String {
    random_bytes::<24>().iter().map(|b| format!("{b:02x}")).collect()
}

fn load_pairing<R: Runtime>(app: &AppHandle<R>) -> Pairing {
    let mut pairing = app
        .store(STORE_FILE)
        .ok()
        .and_then(|s| s.get(STORE_KEY))
        .and_then(|v| serde_json::from_value::<Pairing>(v).ok())
        .unwrap_or_default();
    if pairing.pin.len() != 6 {
        pairing.pin = new_pin();
    }
    pairing
}

fn save_pairing<R: Runtime>(app: &AppHandle<R>, pairing: &Pairing) {
    if let Ok(store) = app.store(STORE_FILE) {
        if let Ok(value) = serde_json::to_value(pairing) {
            store.set(STORE_KEY, value);
            let _ = store.save();
        }
    }
}

/// Names of adapters that aren't the home network: VPNs and virtual machines.
const NOT_HOME: &[&str] = &[
    "vpn", "wireguard", "cyberghost", "nord", "proton", "express", "mullvad", "surfshark", "tailscale",
    "zerotier", "hamachi", "openvpn", "tap", "tun", "vethernet", "hyper-v", "wsl", "virtualbox",
    "vmware", "docker", "loopback", "bluetooth",
];

fn is_vpn_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    NOT_HOME.iter().any(|k| n.contains(k))
}

/// Home-network addresses, best first: private IPv4 on a real adapter (Wi-Fi or Ethernet first,
/// 192.168.x before 172.16–31.x before 10.x). VPN and virtual adapters are left out, since a phone
/// on the Wi-Fi can't reach those.
fn rank_addresses(adapters: &[(String, IpAddr)]) -> Vec<IpAddr> {
    let mut found: Vec<(u8, IpAddr)> = adapters
        .iter()
        .filter(|(name, _)| !is_vpn_name(name))
        .filter_map(|(name, ip)| {
            let IpAddr::V4(v4) = ip else { return None };
            let o = v4.octets();
            let net = match o {
                [192, 168, ..] => 0,
                [172, b, ..] if (16..=31).contains(&b) => 1,
                [10, ..] => 2,
                _ => return None,
            };
            let n = name.to_ascii_lowercase();
            let real = n.contains("wi-fi") || n.contains("wifi") || n.contains("wlan") || n.contains("ethernet");
            Some((net * 2 + u8::from(!real), *ip))
        })
        .collect();
    found.sort();
    found.dedup_by_key(|(_, ip)| *ip);
    found.into_iter().map(|(_, ip)| ip).collect()
}

/// Every adapter's addresses, and whether a VPN adapter has one.
fn adapters() -> (Vec<(String, IpAddr)>, bool) {
    let Ok(networks) = sysinfo::Networks::new_with_refreshed_list() else {
        return (Vec::new(), false);
    };
    let mut list = Vec::new();
    let mut vpn = false;
    for (os_name, data) in &networks {
        let name = os_name.to_string_lossy().into_owned();
        for net in data.ip_networks() {
            if is_vpn_name(&name) && net.addr.is_ipv4() && !net.addr.is_loopback() {
                vpn = vpn || !name.to_ascii_lowercase().contains("bluetooth");
            }
            list.push((name.clone(), net.addr));
        }
    }
    (list, vpn)
}

/// The address the OS would use to reach the internet; the fallback when no adapter qualifies.
/// Connecting a UDP socket sends nothing.
fn route_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

/// Makes a new one-time QR key and the QR code that carries it. The key goes after "#", so the
/// phone's browser never sends it in a request line or a Referer; the page posts it to pair.
fn refresh_qr(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut c = lock(&state.companion);
    let key: String = random_bytes::<16>().iter().map(|b| format!("{b:02x}")).collect();
    c.info.qr_svg = c.info.url.as_deref().and_then(|url| qr_svg(&format!("{url}#k={key}")));
    c.qr_key = Some((key, Instant::now()));
}

fn qr_svg(url: &str) -> Option<String> {
    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    Some(
        code.render::<qrcode::render::svg::Color>()
            .min_dimensions(180, 180)
            .dark_color(qrcode::render::svg::Color("#05121a"))
            .light_color(qrcode::render::svg::Color("#e8f6ff"))
            .build(),
    )
}

/// Starts or stops the server as the setting changes. Checks once a second.
pub fn start(app: AppHandle) {
    {
        let state = app.state::<AppState>();
        let mut c = lock(&state.companion);
        c.pairing = load_pairing(&app);
        c.info.pin = c.pairing.pin.clone();
        c.info.paired = c.pairing.tokens.len();
    }
    tauri::async_runtime::spawn(async move {
        let mut running: Option<(u16, tokio::sync::oneshot::Sender<()>)> = None;
        loop {
            let (on, port) = {
                let state = app.state::<AppState>();
                let s = lock(&state.settings);
                (s.companion, s.companion_port)
            };
            let wanted = on.then_some(port);
            if running.as_ref().map(|(p, _)| *p) != wanted {
                if let Some((_, stop)) = running.take() {
                    let _ = stop.send(());
                    set_info(&app, |i| {
                        i.running = false;
                        i.url = None;
                        i.qr_svg = None;
                    });
                }
                if let Some(port) = wanted {
                    running = serve(app.clone(), port).await.map(|stop| (port, stop));
                }
            }
            // An unused QR key runs out; show a fresh code.
            let stale = running.is_some()
                && lock(&app.state::<AppState>().companion)
                    .qr_key
                    .as_ref()
                    .is_none_or(|(_, made)| made.elapsed() > QR_KEY_LIFE);
            if stale {
                refresh_qr(&app);
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

fn set_info(app: &AppHandle, f: impl FnOnce(&mut CompanionInfo)) {
    let state = app.state::<AppState>();
    f(&mut lock(&state.companion).info);
}

async fn serve(app: AppHandle, port: u16) -> Option<tokio::sync::oneshot::Sender<()>> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            set_info(&app, |i| i.error = Some(format!("Couldn't open port {port}: {e}. Pick another port.")));
            return None;
        }
    };
    let (list, vpn) = adapters();
    let mut urls: Vec<String> = rank_addresses(&list)
        .into_iter()
        .map(|ip| format!("http://{ip}:{port}/"))
        .collect();
    if urls.is_empty() {
        urls.extend(route_ip().map(|ip| format!("http://{ip}:{port}/")));
    }
    let url = urls.first().cloned();
    let other_urls: Vec<String> = urls.into_iter().skip(1).collect();
    set_info(&app, |i| {
        i.other_urls = other_urls;
        i.vpn = vpn;
        i.running = true;
        i.error = if url.is_none() { Some("No home network found.".into()) } else { None };
        i.url = url.clone();
    });
    refresh_qr(&app);
    let router = Router::new()
        .route("/", get(page))
        .route("/assets/{*path}", get(asset))
        .route("/api/pair", post(pair))
        .route("/api/hud", get(hud))
        .route("/api/actions", get(actions))
        .route("/api/action", post(action))
        .route("/api/deck", get(deck).put(save_deck))
        .route("/manifest.webmanifest", get(manifest))
        .route("/icon.png", get(icon))
        .with_state(Arc::new(app));
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    tauri::async_runtime::spawn(async move {
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await;
    });
    Some(stop)
}

type Shared = Arc<AppHandle>;

/// The app's own built pages, as the overlay windows load them.
fn built_asset(app: &AppHandle, path: &str) -> Option<(Vec<u8>, String)> {
    if let Some(asset) = app.asset_resolver().get(path.to_owned()) {
        return Some((asset.bytes().to_vec(), asset.mime_type().to_owned()));
    }
    // Development runs load pages from the dev server; use the last build instead.
    #[cfg(debug_assertions)]
    {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist").join(path.trim_start_matches('/'));
        let bytes = std::fs::read(file).ok()?;
        let mime = match path.rsplit('.').next() {
            Some("html") => "text/html",
            Some("js") => "text/javascript",
            Some("css") => "text/css",
            Some("svg") => "image/svg+xml",
            Some("woff2") => "font/woff2",
            _ => "application/octet-stream",
        };
        return Some((bytes, mime.to_owned()));
    }
    #[allow(unreachable_code)]
    None
}

fn file_response(app: &AppHandle, path: &str) -> Response {
    match built_asset(app, path) {
        Some((bytes, mime)) => ([(header::CONTENT_TYPE, mime)], Body::from(bytes)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn page(State(app): State<Shared>) -> Response {
    file_response(&app, "/phone.html")
}

async fn asset(State(app): State<Shared>, Path(path): Path<String>) -> Response {
    if path.contains("..") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    file_response(&app, &format!("/assets/{path}"))
}

fn authorised(app: &AppHandle, headers: &HeaderMap) -> bool {
    let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
    else {
        return false;
    };
    let state = app.state::<AppState>();
    let c = lock(&state.companion);
    c.pairing.tokens.iter().any(|t| constant_eq(t.as_bytes(), token.as_bytes()))
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Deserialize)]
struct PairRequest {
    /// Typed by hand when the address was entered without the QR code.
    #[serde(default)]
    pin: String,
    /// From the QR code: pairs without the PIN, once.
    #[serde(default)]
    key: String,
}

async fn pair(State(app): State<Shared>, Json(req): Json<PairRequest>) -> Response {
    let state = app.state::<AppState>();
    let (token, by_qr) = {
        let mut c = lock(&state.companion);
        // A good QR key works even during a PIN lockout, so guessing can't block the owner.
        let by_qr = !req.key.is_empty()
            && c.qr_key.as_ref().is_some_and(|(key, made)| {
                made.elapsed() <= QR_KEY_LIFE && constant_eq(req.key.trim().as_bytes(), key.as_bytes())
            });
        if !by_qr && c.locked_until.is_some_and(|t| Instant::now() < t) {
            return (StatusCode::TOO_MANY_REQUESTS, "Too many wrong tries. Wait a minute.").into_response();
        }
        if !by_qr && req.pin.trim().is_empty() && !req.key.is_empty() {
            return (StatusCode::UNAUTHORIZED, "This QR code was already used or ran out. Scan the new one on the PC, or enter the PIN.").into_response();
        }
        if by_qr {
            // Used up: the next phone gets a new code.
            c.qr_key = None;
        } else if !constant_eq(req.pin.trim().as_bytes(), c.pairing.pin.as_bytes()) {
            c.pin_fails += 1;
            if c.pin_fails >= MAX_PIN_FAILS {
                c.pin_fails = 0;
                c.locked_until = Some(Instant::now() + PIN_LOCK);
            }
            return (StatusCode::UNAUTHORIZED, "Wrong PIN.").into_response();
        }
        c.pin_fails = 0;
        let token = new_token();
        c.pairing.tokens.push(token.clone());
        // Keep the last eight phones.
        let excess = c.pairing.tokens.len().saturating_sub(8);
        c.pairing.tokens.drain(..excess);
        c.info.paired = c.pairing.tokens.len();
        save_pairing(&app, &c.pairing);
        (token, by_qr)
    };
    if by_qr {
        refresh_qr(&app);
    }
    Json(serde_json::json!({ "token": token })).into_response()
}

/// What the phone gets each poll: the overlay's payload, plus which game toggles are on (to light
/// deck buttons) and the session so far.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PhonePayload {
    #[serde(flatten)]
    payload: crate::HudPayload,
    toggles: std::collections::BTreeMap<&'static str, bool>,
    session: Option<hud_core::session::Recap>,
}

async fn hud(State(app): State<Shared>, headers: HeaderMap) -> Response {
    if !authorised(&app, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let state = app.state::<AppState>();
    let payload = crate::hud_payload(&state);
    let (toggles, session) = {
        let core = lock(&state.hud);
        (core.toggle_states(), core.session_recap())
    };
    Json(PhonePayload { payload, toggles, session }).into_response()
}

/// The phone deck's pages and buttons, saved on the PC so every paired phone gets the same deck.
fn deck_file(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join("phone-deck.json"))
}

const MAX_DECK_BYTES: usize = 64 * 1024;

async fn deck(State(app): State<Shared>, headers: HeaderMap) -> Response {
    if !authorised(&app, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let saved = deck_file(&app)
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    Json(saved.unwrap_or(serde_json::Value::Null)).into_response()
}

async fn save_deck(State(app): State<Shared>, headers: HeaderMap, body: String) -> Response {
    if !authorised(&app, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if body.len() > MAX_DECK_BYTES || serde_json::from_str::<serde_json::Value>(&body).is_err() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(file) = deck_file(&app) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&file, body) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

/// Lets "Add to Home Screen" open the page full screen, like an app.
async fn manifest() -> Response {
    let body = serde_json::json!({
        "name": "SC HUD Companion",
        "short_name": "SC Deck",
        "start_url": "/",
        "display": "fullscreen",
        "orientation": "any",
        "background_color": "#05121a",
        "theme_color": "#05121a",
        "icons": [{ "src": "/icon.png", "sizes": "512x512", "type": "image/png" }],
    });
    ([(header::CONTENT_TYPE, "application/manifest+json")], body.to_string()).into_response()
}

async fn icon() -> Response {
    static ICON: &[u8] = include_bytes!("../icons/icon.png");
    ([(header::CONTENT_TYPE, "image/png")], ICON).into_response()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActionInfo {
    name: String,
    category: String,
    holdable: bool,
}

async fn game_link(app: &AppHandle) -> Result<sc_telemetry_client::Link, String> {
    let state = app.state::<AppState>();
    let dial = lock(&state.game_dial).clone();
    let Some((addr, passphrase)) = dial else {
        return Err("Not connected to the game.".into());
    };
    sc_telemetry_client::connect(&addr, Some(&passphrase)).await.map_err(|e| e.to_string())
}

async fn actions(State(app): State<Shared>, headers: HeaderMap) -> Response {
    if !authorised(&app, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let result = async {
        let link = game_link(&app).await?;
        sc_telemetry_client::list_triggerable_actions(&link).await.map_err(|e| e.to_string())
    }
    .await;
    match result {
        Ok(list) => Json(
            list.into_iter()
                .map(|a| ActionInfo { name: a.action_name, category: a.category, holdable: a.holdable })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(e) => (StatusCode::SERVICE_UNAVAILABLE, e).into_response(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActionRequest {
    name: String,
    #[serde(default)]
    hold_ms: Option<u32>,
}

/// True when another action may go now; records it.
fn take_action_slot(c: &mut Companion, now: Instant) -> bool {
    while c.recent_actions.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60)) {
        c.recent_actions.pop_front();
    }
    let too_soon = c.recent_actions.back().is_some_and(|t| now.duration_since(*t) < ACTION_GAP);
    if too_soon || c.recent_actions.len() >= ACTIONS_PER_MINUTE {
        return false;
    }
    c.recent_actions.push_back(now);
    true
}

async fn action(State(app): State<Shared>, headers: HeaderMap, Json(req): Json<ActionRequest>) -> Response {
    if !authorised(&app, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if req.name.is_empty() || req.name.len() > 128 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let state = app.state::<AppState>();
    if !take_action_slot(&mut lock(&state.companion), Instant::now()) {
        return (StatusCode::TOO_MANY_REQUESTS, "Slow down.").into_response();
    }
    let hold = req.hold_ms.map(|ms| ms.min(MAX_HOLD_MS));
    let result = async {
        let link = game_link(&app).await?;
        sc_telemetry_client::trigger_game_action(&link, &req.name, hold).await.map_err(|e| e.to_string())
    }
    .await;
    match result {
        Ok(status) => Json(serde_json::json!({ "status": status.as_str_name() })).into_response(),
        Err(e) => (StatusCode::SERVICE_UNAVAILABLE, e).into_response(),
    }
}

/// A new PIN; phones already paired stay paired.
pub fn renew_pin(app: &AppHandle) -> CompanionInfo {
    let state = app.state::<AppState>();
    let mut c = lock(&state.companion);
    c.pairing.pin = new_pin();
    c.info.pin = c.pairing.pin.clone();
    save_pairing(app, &c.pairing);
    c.info.clone()
}

/// Forgets every paired phone.
pub fn unpair_all(app: &AppHandle) -> CompanionInfo {
    let state = app.state::<AppState>();
    let mut c = lock(&state.companion);
    c.pairing.tokens.clear();
    c.info.paired = 0;
    save_pairing(app, &c.pairing);
    c.info.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_and_tokens() {
        let pin = new_pin();
        assert_eq!(pin.len(), 6);
        assert!(pin.bytes().all(|b| b.is_ascii_digit()));
        assert_eq!(new_token().len(), 48);
        assert_ne!(new_token(), new_token());
        assert!(constant_eq(b"123456", b"123456"));
        assert!(!constant_eq(b"123456", b"123457"));
        assert!(!constant_eq(b"12345", b"123456"));
    }

    #[test]
    fn actions_are_rate_limited() {
        let mut c = Companion::default();
        let t = Instant::now();
        assert!(take_action_slot(&mut c, t));
        assert!(!take_action_slot(&mut c, t + Duration::from_millis(100)));
        let mut now = t;
        for _ in 1..ACTIONS_PER_MINUTE {
            now += ACTION_GAP;
            assert!(take_action_slot(&mut c, now));
        }
        now += ACTION_GAP;
        assert!(!take_action_slot(&mut c, now), "31st action in a minute");
        assert!(take_action_slot(&mut c, t + Duration::from_secs(61)));
    }

    #[test]
    fn home_address_skips_vpn_and_link_local() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let list = vec![
            ("CyberGhost-WireGuard-1".to_string(), ip("10.5.145.127")),
            ("Ethernet".to_string(), ip("169.254.168.185")),
            ("vEthernet (WSL)".to_string(), ip("172.20.0.1")),
            ("WiFi".to_string(), ip("192.168.1.228")),
            ("Local Area Connection".to_string(), ip("10.0.0.7")),
        ];
        assert_eq!(rank_addresses(&list), vec![ip("192.168.1.228"), ip("10.0.0.7")]);
    }
}
