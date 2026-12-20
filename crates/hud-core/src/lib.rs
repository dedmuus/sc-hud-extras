//! The overlay's logic, kept apart from the UI so it can be tested without a window.
//!
//! [`HudCore`] takes telemetry frames and gives a [`HudSnapshot`]: the context, the location,
//! the quantum panel or on-foot timer, the arrival banner, alerts, toasts and the ship.

pub mod alerts;
pub mod context;
pub mod events;
pub mod passphrase;
pub mod quantum;
pub mod scenario;
pub mod theme;

use sc_field_catalog::{field, format, Surface};
use sc_telemetry_proto::v1::TelemetryStreamResponse;
use serde::Serialize;

use alerts::Alert;
use context::{Context, OperatorMode};
use events::{EventTracker, Toast};
use theme::Ship;
use quantum::{Banner, QtInput, QuantumTracker, QuantumView};

/// What the overlay shows, sent to the UI.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HudSnapshot {
    pub context: Context,
    pub operator_mode: Option<OperatorMode>,
    /// Display names, outermost first (system, planet, place).
    pub location: Vec<String>,
    pub quantum: Option<QuantumView>,
    /// The remaining distance, formatted like the game's HUD (for example "12.4 Gm").
    pub distance_text: Option<String>,
    pub banner: Option<Banner>,
    /// Alerts, most urgent first.
    pub alerts: Vec<Alert>,
    /// Event toasts, oldest first.
    pub toasts: Vec<Toast>,
    /// The vehicle the player controls.
    pub ship: Option<Ship>,
    /// Game time of the newest frame, in ms since the Unix epoch.
    pub game_time_ms: i64,
}

/// Frames in, snapshots out.
#[derive(Debug)]
pub struct HudCore {
    quantum: QuantumTracker,
    context: Context,
    operator_mode: Option<OperatorMode>,
    location: Vec<String>,
    distance_text: Option<String>,
    events: EventTracker,
    alerts_frame: Option<TelemetryStreamResponse>,
    ship: Option<Ship>,
    last_banner: u64,
}

impl Default for HudCore {
    fn default() -> Self {
        Self {
            quantum: QuantumTracker::new(),
            context: Context::Offline,
            operator_mode: None,
            location: Vec::new(),
            distance_text: None,
            events: EventTracker::default(),
            alerts_frame: None,
            ship: None,
            last_banner: 0,
        }
    }
}

impl HudCore {
    /// Feeds one frame. `wall_ms` stands in for the game time when the frame has none.
    pub fn absorb(&mut self, frame: &TelemetryStreamResponse, wall_ms: i64) {
        let (context, mode) = context::derive(Some(frame));
        self.context = context;
        self.operator_mode = mode;
        let input = QtInput::from_frame(frame, wall_ms);
        self.location = input
            .location
            .iter()
            .map(|place| {
                if place.display_name.is_empty() {
                    place.id.clone()
                } else {
                    place.display_name.clone()
                }
            })
            .collect();
        self.quantum.update(&input);
        self.events.update(frame, self.quantum.now_ms());
        self.ship = Ship::from_frame(frame);
        if let Some(banner) = self.quantum.banner() {
            if banner.seq != self.last_banner {
                self.last_banner = banner.seq;
                if banner.kind == quantum::BannerKind::Arrived {
                    let text = banner.text.clone();
                    self.events
                        .notify(self.quantum.now_ms(), events::ToastKind::QuantumArrival, alerts::Level::Good, text);
                }
            }
        }
        // Alerts need only the vehicle part of the frame.
        self.alerts_frame = Some(TelemetryStreamResponse {
            vehicle: frame.vehicle.clone(),
            ..TelemetryStreamResponse::default()
        });
        self.distance_text = field("qt_dist")
            .and_then(|def| def.read(frame).map(|value| format(def, value, Surface::Title)));
    }

    /// The connection ended: the context goes offline. The quantum latch is kept, so a short
    /// drop doesn't lose the timer.
    pub fn disconnected(&mut self) {
        self.context = Context::Offline;
        self.operator_mode = None;
        self.ship = None;
        self.alerts_frame = None;
        self.events.reset_baseline();
    }

    #[must_use]
    pub fn snapshot(&self) -> HudSnapshot {
        let quantum = self.quantum.view();
        let alerts = alerts::collect(self.alerts_frame.as_ref(), quantum.as_ref());
        HudSnapshot {
            alerts,
            toasts: self.events.toasts().to_vec(),
            ship: self.ship.clone(),
            context: self.context,
            operator_mode: self.operator_mode,
            location: self.location.clone(),
            distance_text: quantum
                .as_ref()
                .filter(|q| q.source == quantum::QtSource::Live)
                .and(self.distance_text.clone()),
            quantum,
            banner: self.quantum.banner().cloned(),
            game_time_ms: self.quantum.now_ms(),
        }
    }
}

impl HudSnapshot {
    /// Streamer mode: hides where the player is and how much money they have.
    pub fn redact(&mut self) {
        const HIDDEN: &str = "Hidden";
        self.location.clear();
        if let Some(q) = self.quantum.as_mut() {
            q.destination = HIDDEN.into();
        }
        if let Some(b) = self.banner.as_mut() {
            b.place = HIDDEN.into();
            b.text = match b.kind {
                quantum::BannerKind::Arrived => "Arrived".into(),
                quantum::BannerKind::CheckPosition => "Should have arrived. Check your position".into(),
            };
        }
        self.toasts.retain(|t| t.kind != events::ToastKind::Money);
        for toast in &mut self.toasts {
            match toast.kind {
                events::ToastKind::Jurisdiction => toast.text = "Entered a new jurisdiction".into(),
                events::ToastKind::QuantumArrival => toast.text = "Arrived".into(),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_hides_places_and_money() {
        let mut core = HudCore::default();
        for frame in scenario::quantum_seat_leave().iter().take(1_260) {
            core.absorb(frame, 0);
        }
        let mut snap = core.snapshot();
        assert!(!snap.location.is_empty());
        assert!(snap.toasts.iter().any(|t| t.kind == events::ToastKind::Money));
        snap.redact();
        assert!(snap.location.is_empty());
        assert!(snap.toasts.iter().all(|t| t.kind != events::ToastKind::Money));
        assert!(snap.toasts.iter().all(|t| !t.text.contains("Hurston")));
        assert!(snap.banner.iter().all(|b| !b.text.contains("Everus")));
    }
}
