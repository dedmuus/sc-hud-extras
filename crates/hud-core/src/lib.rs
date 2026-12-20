//! The overlay's logic, kept apart from the UI so it can be tested without a window.
//!
//! [`HudCore`] takes telemetry frames and gives a [`HudSnapshot`]: the context, the location,
//! the quantum panel or on-foot timer, the arrival banner, alerts, toasts and the ship.

pub mod alerts;
pub mod context;
pub mod events;
pub mod gamelog;
pub mod panels;
pub mod passphrase;
pub mod quantum;
pub mod rates;
pub mod scenario;
pub mod session;
pub mod theme;

use sc_field_catalog::{field, format, Surface};
use sc_telemetry_proto::v1::TelemetryStreamResponse;
use serde::Serialize;

use alerts::Alert;
use context::{Context, OperatorMode};
use events::{EventTracker, Toast};
use panels::{
    ContractTracker, ContractView, LocationView, PerfView, RangeTracker, RangeView, TitleTracker,
    TitleView, VitalsView,
};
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
    pub vitals: Option<VitalsView>,
    pub contract: Option<ContractView>,
    pub place: Option<LocationView>,
    /// Only while the game's debug-info telemetry option is on.
    pub perf: Option<PerfView>,
    pub title: Option<TitleView>,
    pub ranges: RangeView,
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
    vitals: Option<VitalsView>,
    contract: ContractTracker,
    place: Option<LocationView>,
    perf: Option<PerfView>,
    title: TitleTracker,
    ranges: RangeTracker,
    range_warn_percent: f32,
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
            vitals: None,
            contract: ContractTracker::default(),
            place: None,
            perf: None,
            title: TitleTracker::default(),
            ranges: RangeTracker::default(),
            range_warn_percent: 40.0,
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
        let now = self.quantum.now_ms();
        self.vitals = VitalsView::from_frame(frame);
        self.contract.update(frame);
        self.place = LocationView::from_frame(frame);
        self.perf = PerfView::from_frame(frame);
        self.ranges.update(frame, now);
        let traveling = matches!(self.quantum.view(), Some(q) if q.phase == quantum::QtPhase::Traveling);
        self.title.update(&self.location, traveling, now);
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
        self.vitals = None;
        self.perf = None;
        self.title.reset();
    }

    /// Range warnings show at or below this percentage (fuel, quantum fuel, oxygen).
    pub fn set_range_warn_percent(&mut self, percent: f32) {
        self.range_warn_percent = percent.clamp(5.0, 90.0);
    }

    #[must_use]
    pub fn snapshot(&self) -> HudSnapshot {
        let quantum = self.quantum.view();
        let mut alerts = alerts::collect(self.alerts_frame.as_ref(), quantum.as_ref());
        alerts.extend(self.ranges.alerts(self.range_warn_percent));
        let contract = self.contract.view();
        if let Some(ends) = contract.as_ref().and_then(|c| c.ends_at_ms) {
            let left = ends - self.quantum.now_ms();
            if (0..=60_000).contains(&left) {
                alerts.push(Alert {
                    id: alerts::AlertId::ContractDeadline,
                    level: alerts::Level::Danger,
                    text: format!("Contract ends in {}", panels::duration(left as f64 / 1000.0)),
                });
            }
        }
        alerts.sort_by_key(|a| std::cmp::Reverse(a.level));
        HudSnapshot {
            alerts,
            toasts: self.events.toasts().to_vec(),
            ship: self.ship.clone(),
            vitals: self.vitals.clone(),
            contract,
            place: self.place.clone(),
            perf: self.perf.clone(),
            title: self.title.view().cloned(),
            ranges: self.ranges.view().clone(),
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
        self.title = None;
        if let Some(place) = self.place.as_mut() {
            place.path.clear();
            place.jurisdiction = None;
        }
        if let Some(perf) = self.perf.as_mut() {
            perf.shard = None;
        }
        if let Some(contract) = self.contract.as_mut() {
            contract.objective = None;
            contract.giver.clear();
        }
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
