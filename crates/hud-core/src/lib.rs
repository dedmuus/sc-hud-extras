//! The overlay's logic, kept apart from the UI so it can be tested without a window.
//!
//! [`HudCore`] takes telemetry frames and gives a [`HudSnapshot`]: the context, the location,
//! the quantum panel or on-foot timer, and the arrival banner.

pub mod context;
pub mod passphrase;
pub mod quantum;
pub mod scenario;

use sc_field_catalog::{field, format, Surface};
use sc_telemetry_proto::v1::TelemetryStreamResponse;
use serde::Serialize;

use context::{Context, OperatorMode};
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
}

impl Default for HudCore {
    fn default() -> Self {
        Self {
            quantum: QuantumTracker::new(),
            context: Context::Offline,
            operator_mode: None,
            location: Vec::new(),
            distance_text: None,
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
        self.distance_text = field("qt_dist")
            .and_then(|def| def.read(frame).map(|value| format(def, value, Surface::Title)));
    }

    /// The connection ended: the context goes offline. The quantum latch is kept, so a short
    /// drop doesn't lose the timer.
    pub fn disconnected(&mut self) {
        self.context = Context::Offline;
        self.operator_mode = None;
    }

    #[must_use]
    pub fn snapshot(&self) -> HudSnapshot {
        let quantum = self.quantum.view();
        HudSnapshot {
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
