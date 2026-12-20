//! Alerts: conditions that need the player's attention right now. Each has a level that sets
//! the colour of its frame: the theme colour (info), green, orange (caution) or red (danger).
//! In alert-only mode the overlay shows nothing else.

use sc_telemetry_proto::v1::{vehicle_annunciator::AnnunciatorState, TelemetryStreamResponse};
use serde::Serialize;

use crate::quantum::QuantumView;

/// How urgent something is. Ordered: `Danger` is the highest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    Good,
    Caution,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertId {
    QuantumArrivalSoon,
    IncomingMissile,
    HelmetOff,
    OxygenLow,
    FuelLow,
    QuantumFuelLow,
    ContractDeadline,
    MemoryHigh,
    WrongDestination,
}

/// Star Citizen's memory use is high: a long session may be leaking. From the process's
/// working set (an OS statistic), compared with the PC's total memory.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn memory(used_bytes: u64, total_bytes: u64, warn_percent: f32) -> Option<Alert> {
    if total_bytes == 0 || warn_percent <= 0.0 {
        return None;
    }
    let share = used_bytes as f64 / total_bytes as f64 * 100.0;
    (share >= f64::from(warn_percent)).then(|| Alert {
        id: AlertId::MemoryHigh,
        level: Level::Caution,
        text: format!(
            "Star Citizen uses {:.1} GB of {:.0} GB · restart when you can",
            used_bytes as f64 / 1.0e9,
            total_bytes as f64 / 1.0e9
        ),
        short: format!("RAM {:.1} GB", used_bytes as f64 / 1.0e9),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: AlertId,
    pub level: Level,
    pub text: String,
    /// A few words for minimal mode ("FUEL 12m").
    pub short: String,
}

fn major(state: AnnunciatorState) -> bool {
    matches!(state, AnnunciatorState::MajorFlashing | AnnunciatorState::MajorOn)
}

/// The alerts that hold for this frame, most urgent first.
#[must_use]
pub fn collect(frame: Option<&TelemetryStreamResponse>, quantum: Option<&QuantumView>) -> Vec<Alert> {
    let mut alerts = Vec::new();
    let annunciators = frame
        .and_then(|f| f.vehicle.as_ref())
        .and_then(|v| v.state.as_ref())
        .and_then(|s| s.annunciators.as_ref());
    if annunciators.is_some_and(|a| major(a.misl())) {
        alerts.push(Alert {
            id: AlertId::IncomingMissile,
            level: Level::Danger,
            text: "Incoming missile".into(),
            short: "MISSILE".into(),
        });
    }
    if quantum.is_some_and(|q| q.heads_up) {
        alerts.push(Alert {
            id: AlertId::QuantumArrivalSoon,
            level: Level::Caution,
            text: "1 min to arrival · return to seat".into(),
            short: "SEAT · 1 min".into(),
        });
    }
    alerts.sort_by_key(|a| std::cmp::Reverse(a.level));
    alerts
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{VehicleAnnunciator, VehicleFrame, VehicleState};

    #[test]
    fn missile_warning_from_the_annunciator() {
        let mut frame = TelemetryStreamResponse {
            vehicle: Some(VehicleFrame {
                state: Some(VehicleState {
                    annunciators: Some(VehicleAnnunciator::default()),
                    ..VehicleState::default()
                }),
            }),
            ..TelemetryStreamResponse::default()
        };
        assert!(collect(Some(&frame), None).is_empty());
        frame.vehicle.as_mut().unwrap().state.as_mut().unwrap().annunciators.as_mut().unwrap().misl =
            AnnunciatorState::MajorFlashing as i32;
        let alerts = collect(Some(&frame), None);
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].level, Level::Danger);
    }

    #[test]
    fn memory_warning_at_the_share() {
        assert!(memory(20_000_000_000, 32_000_000_000, 75.0).is_none());
        let alert = memory(25_000_000_000, 32_000_000_000, 75.0).unwrap();
        assert_eq!(alert.text, "Star Citizen uses 25.0 GB of 32 GB · restart when you can");
        assert!(memory(25_000_000_000, 32_000_000_000, 0.0).is_none());
    }

    #[test]
    fn levels_are_ordered() {
        assert!(Level::Danger > Level::Caution && Level::Caution > Level::Good && Level::Good > Level::Info);
    }
}
