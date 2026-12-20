#![windows_subsystem = "windows"]

// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

mod catalog;
mod grpc;
mod proto;
mod types;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::Mutex;

use grpc::{GrpcClient, LatestFrame, SharedGrpcClient};
use types::{JsRpcError, JsTelemetryFrame, JsTriggerResult, JsTriggerableAction};

static CONSOLE_OPEN: AtomicBool = AtomicBool::new(false);

struct AutoConnect(Option<String>);

const DEFAULT_ADDRESS: &str = "127.0.0.1:2942";

// Any of --endpoint, --host, or --port implies --connect.
fn parse_autoconnect() -> Option<String> {
    let mut connect = false;
    let mut endpoint: Option<String> = None;
    let mut host: Option<String> = None;
    let mut port: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--connect" | "-c" => connect = true,
            "--endpoint" | "-e" => endpoint = args.next().or(endpoint),
            "--host" => host = args.next().or(host),
            "--port" | "-p" => port = args.next().or(port),
            _ => {}
        }
    }

    let addr = if let Some(e) = endpoint {
        Some(e)
    } else if host.is_some() || port.is_some() {
        Some(format!(
            "{}:{}",
            host.as_deref().unwrap_or("127.0.0.1"),
            port.as_deref().unwrap_or("2942"),
        ))
    } else {
        None
    };

    if connect || addr.is_some() {
        Some(addr.unwrap_or_else(|| DEFAULT_ADDRESS.to_string()))
    } else {
        None
    }
}

#[tauri::command]
fn get_autoconnect(state: tauri::State<'_, AutoConnect>) -> Option<String> {
    state.0.clone()
}

#[tauri::command]
async fn connect(
    app: tauri::AppHandle,
    state: tauri::State<'_, SharedGrpcClient>,
    frame_state: tauri::State<'_, LatestFrame>,
    address: String,
    passphrase: String,
) -> Result<(), String> {
    grpc::connect(app, state.inner(), frame_state.inner(), address, passphrase).await
}

#[tauri::command]
async fn disconnect(
    state: tauri::State<'_, SharedGrpcClient>,
    frame_state: tauri::State<'_, LatestFrame>,
) -> Result<(), String> {
    grpc::disconnect(state.inner(), frame_state.inner()).await;
    Ok(())
}

#[tauri::command]
async fn list_triggerable_actions(
    state: tauri::State<'_, SharedGrpcClient>,
) -> Result<Vec<JsTriggerableAction>, JsRpcError> {
    grpc::list_triggerable_actions(state.inner()).await
}

#[tauri::command]
async fn trigger_game_action(
    state: tauri::State<'_, SharedGrpcClient>,
    action_name: String,
) -> Result<JsTriggerResult, JsRpcError> {
    grpc::trigger_game_action(state.inner(), action_name).await
}

#[tauri::command]
fn get_field_catalog() -> Vec<catalog::JsFieldDef> {
    catalog::definitions()
}

// Taking the frame means each frame reaches the frontend at most once.
#[tauri::command]
fn get_latest_frame(state: tauri::State<'_, LatestFrame>) -> Option<JsTelemetryFrame> {
    grpc::lock_frame(state.inner()).take()
}

#[tauri::command]
fn toggle_console() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Console::{AllocConsole, FreeConsole, GetConsoleWindow};

        if CONSOLE_OPEN.load(Ordering::Relaxed) {
            unsafe { let _ = FreeConsole(); }
            CONSOLE_OPEN.store(false, Ordering::Relaxed);
            false
        } else {
            let had_console = unsafe { !GetConsoleWindow().is_invalid() };
            if !had_console {
                unsafe { let _ = AllocConsole(); }
            }
            CONSOLE_OPEN.store(true, Ordering::Relaxed);
            eprintln!("[console] Debug console opened");
            true
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(GrpcClient::new())) as SharedGrpcClient)
        .manage(Arc::new(std::sync::Mutex::new(None::<JsTelemetryFrame>)) as LatestFrame)
        .manage(AutoConnect(parse_autoconnect()))
        .invoke_handler(tauri::generate_handler![connect, disconnect, get_latest_frame, toggle_console, get_autoconnect, list_triggerable_actions, trigger_game_action, get_field_catalog])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
