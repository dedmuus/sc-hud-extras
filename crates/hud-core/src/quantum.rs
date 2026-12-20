//! Quantum travel: the live panel, the latch that keeps the timer going after you leave the seat,
//! and the arrival banner.
//!
//! The game sends vehicle data only while you sit at the controls. When you stand up during a
//! jump, the tracker stores the arrival time (frame game time + ETA) and counts down on its own.
//! At zero it shows "Arrived at <place>"; the actor location, which is still sent on foot,
//! confirms it. If the location doesn't match about 30 s after zero, it shows
//! "Should have arrived. Check your position" instead. Sitting back down hands over to live data.

use sc_telemetry_proto::v1::{
    game_event::GameEventType, LocationName, QuantumTravelState, TelemetryStreamResponse,
    VehicleQuantumTravel,
};
use serde::Serialize;

/// The latch shows a heads-up this long before arrival.
pub const HEADS_UP_MS: i64 = 60_000;
/// After zero, the location must match within this time, or the banner asks you to check.
pub const CONFIRM_WINDOW_MS: i64 = 30_000;
/// A seated jump whose last ETA was at most this long counts as arrived when travel ends.
const ARRIVAL_SLACK_S: f32 = 5.0;
/// How long the "Arrived at" banner stays.
pub const ARRIVED_BANNER_MS: i64 = 8_000;
/// How long the "Check your position" banner stays.
pub const CHECK_BANNER_MS: i64 = 12_000;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Destination {
    id: String,
    name: String,
}

impl Destination {
    fn from_proto(location: &LocationName) -> Option<Self> {
        let name = if location.display_name.trim().is_empty() {
            location.id.trim()
        } else {
            location.display_name.trim()
        };
        (!name.is_empty()).then(|| Self {
            id: location.id.clone(),
            name: name.to_owned(),
        })
    }

    /// Whether the actor's location hierarchy contains this destination.
    fn reached(&self, hierarchy: &[LocationName]) -> bool {
        hierarchy.iter().any(|place| {
            (!self.id.is_empty() && place.id == self.id)
                || (!place.display_name.is_empty()
                    && place.display_name.trim().eq_ignore_ascii_case(&self.name))
        })
    }
}

/// Where the panel's numbers come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QtSource {
    /// Seated: straight from the vehicle frame.
    Live,
    /// Out of the seat: counted down from the stored arrival time.
    Latch,
}

/// The phase of the jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QtPhase {
    Aligning,
    Traveling,
}

/// What the quantum panel or the on-foot timer shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumView {
    pub source: QtSource,
    pub phase: QtPhase,
    pub destination: String,
    /// Seconds to arrival, or `None` when the game gives none yet.
    pub eta_seconds: Option<f64>,
    /// Metres left. Live only.
    pub distance_m: Option<f64>,
    /// Spool and calibration, 0..1. Live only.
    pub spool: f32,
    pub calibration: f32,
    /// Latch only: arrival is a minute or less away.
    pub heads_up: bool,
}

/// What the banner says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BannerKind {
    Arrived,
    CheckPosition,
}

/// The banner at the top of the screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Banner {
    /// Changes with every new banner, so the UI can replay its animation.
    pub seq: u64,
    pub kind: BannerKind,
    pub place: String,
    pub text: String,
    /// The actor's location matched the destination.
    pub confirmed: bool,
}

#[derive(Clone, Debug)]
struct Live {
    dest: Destination,
    state: QuantumTravelState,
    eta: Option<f32>,
    distance: Option<f64>,
    spool: f32,
    calibration: f32,
    at_ms: i64,
}

#[derive(Clone, Debug)]
struct Latch {
    dest: Destination,
    arrival_ms: i64,
}

#[derive(Clone, Debug)]
struct Pending {
    dest: Destination,
    zero_ms: i64,
}

/// One frame's worth of input, taken from the telemetry frame.
#[derive(Clone, Debug, Default)]
pub struct QtInput<'a> {
    /// The frame's game time in ms (or the wall clock when the frame has none).
    pub now_ms: i64,
    /// `vehicle.state.quantum_travel`, present only while at the controls of a ship with a drive.
    pub quantum: Option<&'a VehicleQuantumTravel>,
    /// The vehicle frame is present (at the controls).
    pub at_controls: bool,
    /// The actor's location hierarchy.
    pub location: &'a [LocationName],
    /// The frame holds a death or respawn event.
    pub died: bool,
}

impl<'a> QtInput<'a> {
    /// Reads the input from a frame. `wall_ms` is used when the frame carries no game time.
    #[must_use]
    pub fn from_frame(frame: &'a TelemetryStreamResponse, wall_ms: i64) -> Self {
        let now_ms = frame
            .header
            .as_ref()
            .map(|h| h.game_time_unix_ms)
            .filter(|&ms| ms > 0)
            .unwrap_or(wall_ms);
        let vehicle = frame.vehicle.as_ref().and_then(|v| v.state.as_ref());
        let location = frame
            .actor
            .as_ref()
            .and_then(|a| a.state.as_ref())
            .and_then(|s| s.location.as_ref())
            .map_or(&[][..], |l| l.hierarchy.as_slice());
        let died = frame.events.as_ref().is_some_and(|events| {
            events.events.iter().any(|e| {
                matches!(
                    e.r#type(),
                    GameEventType::ActorDead | GameEventType::ActorRespawn
                )
            })
        });
        Self {
            now_ms,
            quantum: vehicle.and_then(|v| v.quantum_travel.as_ref()),
            at_controls: vehicle.is_some(),
            location,
            died,
        }
    }
}

/// Follows quantum travel across frames.
#[derive(Debug, Default)]
pub struct QuantumTracker {
    live: Option<Live>,
    latch: Option<Latch>,
    pending: Option<Pending>,
    banner: Option<(Banner, i64)>,
    banner_seq: u64,
    now_ms: i64,
}

impl QuantumTracker {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one frame.
    pub fn update(&mut self, input: &QtInput<'_>) {
        let now = input.now_ms;
        self.now_ms = now;

        if input.died {
            self.live = None;
            self.latch = None;
            self.pending = None;
        }

        match input.quantum.filter(|_| input.at_controls) {
            Some(qt) => self.seated(qt, input),
            None => self.unseated(),
        }

        if let Some(latch) = self.latch.take() {
            if latch.dest.reached(input.location) {
                self.show(BannerKind::Arrived, &latch.dest, true);
            } else if now >= latch.arrival_ms {
                self.show(BannerKind::Arrived, &latch.dest, false);
                self.pending = Some(Pending {
                    dest: latch.dest,
                    zero_ms: latch.arrival_ms,
                });
            } else {
                self.latch = Some(latch);
            }
        }

        if let Some(pending) = self.pending.take() {
            if pending.dest.reached(input.location) {
                if let Some((banner, _)) = &mut self.banner {
                    if banner.kind == BannerKind::Arrived && banner.place == pending.dest.name {
                        banner.confirmed = true;
                    }
                }
            } else if now >= pending.zero_ms + CONFIRM_WINDOW_MS {
                self.show(BannerKind::CheckPosition, &pending.dest, false);
            } else {
                self.pending = Some(pending);
            }
        }

        if self.banner.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.banner = None;
        }
    }

    fn seated(&mut self, qt: &VehicleQuantumTravel, input: &QtInput<'_>) {
        let state = qt.state();
        let active = matches!(
            state,
            QuantumTravelState::Aligning | QuantumTravelState::Traveling
        );
        let dest = qt.destination.as_ref().and_then(Destination::from_proto);
        if let (true, Some(dest)) = (active, dest) {
            // Live data replaces the latch; a new jump starts fresh.
            self.latch = None;
            self.pending = None;
            self.live = Some(Live {
                dest,
                state,
                eta: qt.eta_seconds,
                distance: qt.remaining_distance_m,
                spool: qt.spool_ratio,
                calibration: qt.calibration_ratio,
                at_ms: input.now_ms,
            });
            return;
        }

        // Travel isn't running (any more).
        if let Some(live) = self.live.take() {
            let near_zero = live.eta.is_some_and(|eta| eta <= ARRIVAL_SLACK_S);
            if live.state == QuantumTravelState::Traveling && near_zero {
                let confirmed = live.dest.reached(input.location);
                self.show(BannerKind::Arrived, &live.dest, confirmed);
            }
        }
        // Back in the seat after a latch, and the jump is over.
        if let Some(latch) = self.latch.take() {
            let due = input.now_ms >= latch.arrival_ms - i64::from(ARRIVAL_SLACK_S as i32) * 1000;
            let reached = latch.dest.reached(input.location);
            if due || reached {
                self.show(BannerKind::Arrived, &latch.dest, reached);
            }
        }
    }

    fn unseated(&mut self) {
        let Some(live) = self.live.take() else {
            return;
        };
        // Only a jump in progress is latched; aligning hasn't left yet.
        if live.state == QuantumTravelState::Traveling {
            if let Some(eta) = live.eta {
                #[allow(clippy::cast_possible_truncation)]
                let eta_ms = (f64::from(eta) * 1000.0).round() as i64;
                self.latch = Some(Latch {
                    dest: live.dest,
                    arrival_ms: live.at_ms + eta_ms,
                });
            }
        }
    }

    fn show(&mut self, kind: BannerKind, dest: &Destination, confirmed: bool) {
        self.banner_seq += 1;
        let (text, duration) = match kind {
            BannerKind::Arrived => (format!("Arrived at {}", dest.name), ARRIVED_BANNER_MS),
            BannerKind::CheckPosition => (
                "Should have arrived. Check your position".to_owned(),
                CHECK_BANNER_MS,
            ),
        };
        self.banner = Some((
            Banner {
                seq: self.banner_seq,
                kind,
                place: dest.name.clone(),
                text,
                confirmed,
            },
            self.now_ms + duration,
        ));
    }

    /// The quantum panel or on-foot timer, if either should show.
    #[must_use]
    pub fn view(&self) -> Option<QuantumView> {
        if let Some(live) = &self.live {
            return Some(QuantumView {
                source: QtSource::Live,
                phase: if live.state == QuantumTravelState::Traveling {
                    QtPhase::Traveling
                } else {
                    QtPhase::Aligning
                },
                destination: live.dest.name.clone(),
                eta_seconds: live.eta.map(f64::from),
                distance_m: live.distance,
                spool: live.spool,
                calibration: live.calibration,
                heads_up: false,
            });
        }
        let latch = self.latch.as_ref()?;
        let remaining_ms = (latch.arrival_ms - self.now_ms).max(0);
        #[allow(clippy::cast_precision_loss)]
        let eta = remaining_ms as f64 / 1000.0;
        Some(QuantumView {
            source: QtSource::Latch,
            phase: QtPhase::Traveling,
            destination: latch.dest.name.clone(),
            eta_seconds: Some(eta),
            distance_m: None,
            spool: 1.0,
            calibration: 1.0,
            heads_up: remaining_ms <= HEADS_UP_MS,
        })
    }

    /// The banner, if one is showing.
    #[must_use]
    pub fn banner(&self) -> Option<&Banner> {
        self.banner.as_ref().map(|(banner, _)| banner)
    }

    /// The game time of the last frame, in ms.
    #[must_use]
    pub fn now_ms(&self) -> i64 {
        self.now_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(id: &str, name: &str) -> LocationName {
        LocationName {
            id: id.to_owned(),
            display_name: name.to_owned(),
        }
    }

    fn qt(state: QuantumTravelState, eta: Option<f32>) -> VehicleQuantumTravel {
        VehicleQuantumTravel {
            state: state as i32,
            destination: Some(place("dest-1", "Everus Harbor")),
            eta_seconds: eta,
            remaining_distance_m: eta.map(|e| f64::from(e) * 1.0e6),
            spool_ratio: 1.0,
            calibration_ratio: 1.0,
        }
    }

    fn seated<'a>(now_ms: i64, q: &'a VehicleQuantumTravel, at: &'a [LocationName]) -> QtInput<'a> {
        QtInput {
            now_ms,
            quantum: Some(q),
            at_controls: true,
            location: at,
            died: false,
        }
    }

    fn on_foot(now_ms: i64, at: &[LocationName]) -> QtInput<'_> {
        QtInput {
            now_ms,
            quantum: None,
            at_controls: false,
            location: at,
            died: false,
        }
    }

    const SPACE: &[LocationName] = &[];

    #[test]
    fn live_travel_shows_the_panel() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Aligning, None);
        t.update(&seated(1_000, &q, SPACE));
        let view = t.view().expect("panel");
        assert_eq!(view.phase, QtPhase::Aligning);
        assert_eq!(view.source, QtSource::Live);
        let q = qt(QuantumTravelState::Traveling, Some(90.0));
        t.update(&seated(2_000, &q, SPACE));
        let view = t.view().expect("panel");
        assert_eq!(view.phase, QtPhase::Traveling);
        assert_eq!(view.eta_seconds, Some(90.0));
        assert_eq!(view.destination, "Everus Harbor");
    }

    #[test]
    fn idle_drive_shows_nothing() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Idle, None);
        t.update(&seated(1_000, &q, SPACE));
        assert!(t.view().is_none());
        assert!(t.banner().is_none());
    }

    #[test]
    fn leaving_the_seat_mid_jump_latches_the_arrival_time() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(90.0));
        t.update(&seated(10_000, &q, SPACE));
        t.update(&on_foot(10_050, SPACE));
        let view = t.view().expect("latched timer");
        assert_eq!(view.source, QtSource::Latch);
        assert!((view.eta_seconds.unwrap() - 89.95).abs() < 0.01);
        assert!(!view.heads_up);

        t.update(&on_foot(10_000 + 31_000, SPACE));
        assert!(t.view().unwrap().heads_up, "a minute or less to go");

        // Zero: the banner shows, not yet confirmed.
        t.update(&on_foot(100_000, SPACE));
        assert!(t.view().is_none());
        let banner = t.banner().expect("banner").clone();
        assert_eq!(banner.kind, BannerKind::Arrived);
        assert_eq!(banner.text, "Arrived at Everus Harbor");
        assert!(!banner.confirmed);

        // The location confirms it; no warning follows.
        let there = [place("stanton", "Stanton"), place("dest-1", "Everus Harbor")];
        t.update(&on_foot(103_000, &there));
        assert!(t.banner().unwrap().confirmed);
        t.update(&on_foot(140_000, &there));
        assert!(t.banner().is_none(), "the banner expired and no warning showed");
    }

    #[test]
    fn no_matching_location_30s_after_zero_asks_to_check() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(20.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        t.update(&on_foot(20_000, SPACE));
        assert_eq!(t.banner().unwrap().kind, BannerKind::Arrived);
        t.update(&on_foot(49_000, SPACE));
        assert_ne!(t.banner().map(|b| b.kind), Some(BannerKind::CheckPosition));
        t.update(&on_foot(50_100, SPACE));
        let banner = t.banner().expect("warning");
        assert_eq!(banner.kind, BannerKind::CheckPosition);
        assert_eq!(banner.text, "Should have arrived. Check your position");
    }

    #[test]
    fn early_location_match_confirms_before_zero() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(60.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        let there = [place("", "everus harbor")];
        t.update(&on_foot(30_000, &there));
        assert!(t.view().is_none());
        let banner = t.banner().unwrap();
        assert!(banner.confirmed);
    }

    #[test]
    fn sitting_back_down_hands_over_to_live_data() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(90.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        assert_eq!(t.view().unwrap().source, QtSource::Latch);
        let q = qt(QuantumTravelState::Traveling, Some(40.0));
        t.update(&seated(50_000, &q, SPACE));
        let view = t.view().unwrap();
        assert_eq!(view.source, QtSource::Live);
        assert_eq!(view.eta_seconds, Some(40.0));
    }

    #[test]
    fn aligning_when_leaving_the_seat_does_not_latch() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Aligning, Some(90.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        assert!(t.view().is_none());
    }

    #[test]
    fn a_seated_arrival_shows_the_banner_and_an_interruption_does_not() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(1.0));
        t.update(&seated(0, &q, SPACE));
        let q = qt(QuantumTravelState::Cooldown, None);
        t.update(&seated(1_000, &q, SPACE));
        assert_eq!(t.banner().unwrap().kind, BannerKind::Arrived);

        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(50.0));
        t.update(&seated(0, &q, SPACE));
        let q = qt(QuantumTravelState::Cooldown, None);
        t.update(&seated(1_000, &q, SPACE));
        assert!(t.banner().is_none());
    }

    #[test]
    fn a_new_jump_replaces_the_latch() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(90.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        let mut q2 = qt(QuantumTravelState::Aligning, None);
        q2.destination = Some(place("dest-2", "Port Tressler"));
        t.update(&seated(5_000, &q2, SPACE));
        let view = t.view().unwrap();
        assert_eq!(view.destination, "Port Tressler");
        assert_eq!(view.source, QtSource::Live);
    }

    #[test]
    fn death_clears_the_latch() {
        let mut t = QuantumTracker::new();
        let q = qt(QuantumTravelState::Traveling, Some(90.0));
        t.update(&seated(0, &q, SPACE));
        t.update(&on_foot(100, SPACE));
        let mut input = on_foot(200, SPACE);
        input.died = true;
        t.update(&input);
        assert!(t.view().is_none());
    }
}
