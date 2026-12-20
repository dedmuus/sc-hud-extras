// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

use serde::Serialize;
use std::sync::{Arc, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use tonic::{Code, Status};

use sc_telemetry_client::{ContractLatch, Link, Passphrase};

use crate::proto::game_telemetry_service_client::GameTelemetryServiceClient;
use crate::proto::{TelemetryStreamRequest, TriggerGameActionRequest};
use crate::types::{JsRpcError, JsTelemetryFrame, JsTriggerResult, JsTriggerableAction};

type TelemetryClient = GameTelemetryServiceClient<Link>;

fn telemetry_client(link: &Link) -> TelemetryClient {
    sc_telemetry_client::service_client(link)
}

fn parse_passphrase(pasted: &str) -> Result<Passphrase, String> {
    match Passphrase::parse(pasted) {
        Ok(Some(passphrase)) => Ok(passphrase),
        Ok(None) => Err("Enter the passphrase. Copy it from Options > Comms, FOIP, VR & Head Tracking in the game.".to_string()),
        Err(e) => Err(format!("Check the passphrase: {e}.")),
    }
}

/// Payload of telemetry-disconnected: why the telemetry stream ended.
#[derive(Clone, Serialize)]
struct JsStreamEnd {
    /// "closed", "error" or "unauthenticated".
    reason: &'static str,
    message: Option<String>,
}

impl JsStreamEnd {
    fn from_status(status: &Status) -> Self {
        let reason = if status.code() == Code::Unauthenticated { "unauthenticated" } else { "error" };
        Self { reason, message: Some(status.to_string()) }
    }
}

pub struct GrpcClient {
    cancel_token: CancellationToken,
    handle: Option<tokio::task::JoinHandle<()>>,
    link: Option<Link>, // None while disconnected
}

impl GrpcClient {
    pub fn new() -> Self {
        Self {
            cancel_token: CancellationToken::new(),
            handle: None,
            link: None,
        }
    }
}

pub type SharedGrpcClient = Arc<Mutex<GrpcClient>>;

/// Holds only the newest frame. Don't push frames with `app.emit()`: it starves WebView2 rendering.
pub type LatestFrame = Arc<std::sync::Mutex<Option<JsTelemetryFrame>>>;

pub fn lock_frame(latest_frame: &LatestFrame) -> MutexGuard<'_, Option<JsTelemetryFrame>> {
    // Every write replaces the whole frame, so a poisoned lock still holds a valid value.
    latest_frame.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn stop_stream(client: &mut GrpcClient) {
    client.cancel_token.cancel();
    if let Some(h) = client.handle.take() {
        let _ = h.await;
    }
}

/// Returns once TCP connects. A wrong passphrase arrives later as telemetry-disconnected, reason "unauthenticated".
pub async fn connect(
    app: AppHandle,
    client: &SharedGrpcClient,
    latest_frame: &LatestFrame,
    address: String,
    passphrase: String,
) -> Result<(), String> {
    let passphrase = parse_passphrase(&passphrase)?;

    let mut guard = client.lock().await;
    stop_stream(&mut guard).await;
    *lock_frame(latest_frame) = None;

    let token = CancellationToken::new();
    guard.cancel_token = token.clone();

    eprintln!("[grpc] Connecting to {}", address);
    let link = sc_telemetry_client::connect(&address, Some(&passphrase))
        .await
        .map_err(|e| format!("Connection failed: {}", e))?;

    let stream_client = telemetry_client(&link);
    guard.link = Some(link);

    // Don't await the stream open: on the main menu the game holds the headers until its first frame.
    let latest_frame = Arc::clone(latest_frame);
    let handle = tokio::spawn(stream_task(app, stream_client, token, address, latest_frame));

    guard.handle = Some(handle);
    eprintln!("[grpc] Socket up; stream task spawned, returning Ok");
    Ok(())
}

async fn stream_task(
    app: AppHandle,
    mut grpc_client: TelemetryClient,
    token: CancellationToken,
    address: String,
    latest_frame: LatestFrame,
) {
    // NOTE: WebView2 freezes if an emit arrives before the connect() result dispatches.
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // Signal connected before the stream opens: a game on the main menu sends no frames.
    let _ = app.emit("telemetry-connected", &address);
    eprintln!("[grpc] Emitted telemetry-connected");

    eprintln!("[grpc] Opening telemetry stream");
    let mut stream = tokio::select! {
        _ = token.cancelled() => {
            eprintln!("[grpc] Cancelled before stream opened");
            return;
        }
        // Cancel-safe: dropping the pending stream-open RPC loses nothing.
        res = grpc_client.telemetry_stream(TelemetryStreamRequest {}) => match res {
            Ok(response) => response.into_inner(),
            Err(e) => {
                eprintln!("[grpc] Stream RPC failed: {}", e);
                let _ = app.emit("telemetry-disconnected", JsStreamEnd::from_status(&e));
                return;
            }
        }
    };

    let mut frame_count: u64 = 0;
    // One latch per stream, so that a reconnect starts without a contract.
    let mut contracts = ContractLatch::default();

    loop {
        tokio::select! {
            _ = token.cancelled() => {
                eprintln!("[grpc] Stream cancelled");
                break;
            }
            // Cancel-safe: Streaming::message() keeps partial data in the stream, not in the future.
            msg = stream.message() => {
                match msg {
                    Ok(Some(frame)) => {
                        frame_count += 1;
                        contracts.absorb(&frame);
                        let frame = JsTelemetryFrame::from_response(frame, contracts.current());
                        *lock_frame(&latest_frame) = Some(frame);

                        if frame_count <= 3 || frame_count.is_multiple_of(1000) {
                            eprintln!("[grpc] Stored frame {}", frame_count);
                        }
                    }
                    Ok(None) => {
                        eprintln!("[grpc] Stream ended (server closed)");
                        let _ = app.emit("telemetry-disconnected", JsStreamEnd { reason: "closed", message: None });
                        break;
                    }
                    Err(e) => {
                        eprintln!("[grpc] Stream error: {}", e);
                        let _ = app.emit("telemetry-disconnected", JsStreamEnd::from_status(&e));
                        break;
                    }
                }
            }
        }
    }
}

pub async fn disconnect(client: &SharedGrpcClient, latest_frame: &LatestFrame) {
    eprintln!("[grpc] Disconnecting");
    let mut guard = client.lock().await;
    stop_stream(&mut guard).await;
    guard.link = None;
    *lock_frame(latest_frame) = None;
    eprintln!("[grpc] Disconnected");
}

fn log_rpc_error(err: &JsRpcError) {
    eprintln!("[grpc] {}", err.to_log_line());
}

async fn active_link(client: &SharedGrpcClient, rpc: &str) -> Result<Link, JsRpcError> {
    // Callers must not hold the client lock across the RPC await, so this returns a link of its own.
    client.lock().await.link.clone().ok_or_else(|| {
        JsRpcError::local(rpc, "No active connection to the game client.")
    })
}

/// Triggers one press of an action. A non-OK game status is a result, not an error.
pub async fn trigger_game_action(
    client: &SharedGrpcClient,
    action_name: String,
) -> Result<JsTriggerResult, JsRpcError> {
    const RPC: &str = "TriggerGameAction";
    let link = active_link(client, RPC).await.inspect_err(log_rpc_error)?;
    // Not sc_telemetry_client::trigger_game_action: the viewer also shows the game's message.
    let mut grpc_client = telemetry_client(&link);
    let call = grpc_client.trigger_game_action(TriggerGameActionRequest { action_name, hold_ms: None });
    let response = sc_telemetry_client::with_rpc_timeout(call)
        .await
        .map_err(|e| JsRpcError::from_status(RPC, &e))
        .inspect_err(log_rpc_error)?;
    Ok(JsTriggerResult::from(response.into_inner()))
}

pub async fn list_triggerable_actions(
    client: &SharedGrpcClient,
) -> Result<Vec<JsTriggerableAction>, JsRpcError> {
    const RPC: &str = "ListTriggerableActions";
    let link = active_link(client, RPC).await.inspect_err(log_rpc_error)?;
    let actions = sc_telemetry_client::list_triggerable_actions(&link)
        .await
        .map_err(|e| JsRpcError::from_client_error(RPC, &e))
        .inspect_err(log_rpc_error)?;
    Ok(actions.into_iter().map(Into::into).collect())
}
