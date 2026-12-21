//! Data for the information panels: on-foot vitals, the tracked contract, the location line,
//! the performance strip, the arrival title, and the range values behind the range warnings.

use sc_telemetry_proto::v1::{ContractDetails, Gauge, TelemetryStreamResponse};
use serde::Serialize;

use crate::alerts::{Alert, AlertId, Level};
use crate::rates::RateTracker;

// ---------- Vitals ----------

/// Vital signs, as 0..100 percentages. `low` lists the ones worth a look.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VitalsView {
    pub health: Option<f32>,
    pub oxygen: Option<f32>,
    pub hunger: Option<f32>,
    pub thirst: Option<f32>,
    /// Body temperature in °C.
    pub body_temp: Option<f32>,
    /// Ids of low values: "health", "oxygen", "hunger", "thirst", "temp".
    pub low: Vec<&'static str>,
}

fn percent(g: Option<&Gauge>) -> Option<f32> {
    let g = g?;
    (g.max > 0.0).then(|| (g.current / g.max * 100.0).clamp(0.0, 100.0))
}

/// Body temperature outside this range (°C) counts as low. Health, oxygen, food and drink use
/// the player's "vitals low at" percentage instead.
const TEMP_RANGE: (f32, f32) = (35.0, 39.0);

/// Default for "vitals low at", in percent.
pub const VITALS_LOW_DEFAULT: f32 = 40.0;

impl VitalsView {
    #[must_use]
    pub fn from_frame(frame: &TelemetryStreamResponse, low_percent: f32) -> Option<Self> {
        let v = frame.actor.as_ref()?.vitals.as_ref()?;
        let mut view = Self {
            health: percent(v.health.as_ref()),
            oxygen: percent(v.oxygen.as_ref()),
            hunger: percent(v.hunger.as_ref()),
            thirst: percent(v.thirst.as_ref()),
            body_temp: v.body_temperature.as_ref().map(|g| g.current).filter(|t| *t != 0.0),
            low: Vec::new(),
        };
        let below = |value: Option<f32>, limit: f32| value.is_some_and(|x| x <= limit);
        if below(view.health, low_percent) {
            view.low.push("health");
        }
        if below(view.oxygen, low_percent) {
            view.low.push("oxygen");
        }
        if below(view.hunger, low_percent) {
            view.low.push("hunger");
        }
        if below(view.thirst, low_percent) {
            view.low.push("thirst");
        }
        if view
            .body_temp
            .is_some_and(|t| t < TEMP_RANGE.0 || t > TEMP_RANGE.1)
        {
            view.low.push("temp");
        }
        Some(view)
    }
}

// ---------- Contract ----------

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractView {
    pub title: String,
    pub giver: String,
    pub objective: Option<String>,
    pub done: u32,
    pub total: u32,
    /// When it times out, UTC ms. `None` when it has no time limit.
    pub ends_at_ms: Option<i64>,
}

/// Keeps the tracked contract: the game sends its details once per revision.
#[derive(Debug, Default)]
pub struct ContractTracker {
    revision: Option<u32>,
    details: Option<ContractDetails>,
}

impl ContractTracker {
    pub fn update(&mut self, frame: &TelemetryStreamResponse) {
        let Some(state) = frame.actor.as_ref().and_then(|a| a.state.as_ref()) else {
            return;
        };
        let Some(tracked) = state.tracked_contract.as_ref() else {
            self.revision = None;
            self.details = None;
            return;
        };
        // A new revision without details yet keeps the old ones until they arrive.
        if let Some(details) = &tracked.details {
            self.details = Some(details.clone());
        }
        self.revision = Some(tracked.revision);
    }

    #[must_use]
    pub fn view(&self) -> Option<ContractView> {
        let d = self.details.as_ref()?;
        Some(ContractView {
            title: d.title.clone(),
            giver: d.giver_name.clone(),
            objective: d.current_objective.as_ref().map(|o| o.text.clone()),
            done: d.objectives_completed,
            total: d.objectives_total,
            ends_at_ms: d.ends_at_unix_ms,
        })
    }
}

/// Colour step of a contract deadline: 10, 5 and 1 minutes left.
#[must_use]
pub fn deadline_level(ms_left: i64) -> Level {
    match ms_left {
        i64::MIN..=60_000 => Level::Danger,
        60_001..=300_000 => Level::Caution,
        300_001..=600_000 => Level::Good,
        _ => Level::Info,
    }
}

// ---------- Location line ----------

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationView {
    /// Outermost first.
    pub path: Vec<String>,
    pub jurisdiction: Option<String>,
    pub armistice: bool,
    pub crime_stat: u32,
}

fn name(place: &sc_telemetry_proto::v1::LocationName) -> String {
    if place.display_name.is_empty() {
        place.id.clone()
    } else {
        place.display_name.clone()
    }
}

impl LocationView {
    #[must_use]
    pub fn from_frame(frame: &TelemetryStreamResponse) -> Option<Self> {
        let state = frame.actor.as_ref()?.state.as_ref()?;
        let location = state.location.as_ref()?;
        Some(Self {
            path: location.hierarchy.iter().map(name).collect(),
            jurisdiction: location.jurisdiction.as_ref().map(name).filter(|n| !n.is_empty()),
            armistice: location.armistice_zone,
            crime_stat: state.crime_stat,
        })
    }
}

// ---------- Performance ----------

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfView {
    pub fps: f32,
    pub frame_ms: f32,
    pub gpu_ms: Option<f32>,
    pub ping_ms: Option<f32>,
    pub packet_loss: Option<f32>,
    pub server_fps: Option<f32>,
    pub vram_used_mb: Option<u32>,
    pub vram_budget_mb: Option<u32>,
    pub shard: Option<String>,
}

impl PerfView {
    /// Only while the game's "debug info" telemetry option is on.
    #[must_use]
    pub fn from_frame(frame: &TelemetryStreamResponse) -> Option<Self> {
        let d = frame.game.as_ref()?.debug.as_ref()?;
        Some(Self {
            fps: d.fps,
            frame_ms: d.frame_time_ms,
            gpu_ms: d.gpu_ms,
            ping_ms: d.network.as_ref().map(|n| n.ping_ms),
            packet_loss: d.network.as_ref().map(|n| n.packet_loss_percent),
            server_fps: d.server.as_ref().map(|s| s.fps),
            vram_used_mb: d.vram.as_ref().map(|v| v.used_mb),
            vram_budget_mb: d.vram.as_ref().map(|v| v.budget_mb),
            shard: d
                .shard_name
                .clone()
                .or_else(|| d.shard_id.clone())
                .filter(|s| !s.is_empty()),
        })
    }
}

// ---------- Arrival title ----------

/// A large, short-lived title at the top middle when the player reaches a new place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TitleView {
    pub seq: u64,
    pub place: String,
    /// The places around it, innermost first ("Hurston · Stanton").
    pub sub: String,
    #[serde(skip)]
    pub until_ms: i64,
}

/// How long the place must hold before its title shows, and how long the title stays.
const TITLE_SETTLE_MS: i64 = 2_000;
const TITLE_MS: i64 = 6_000;

#[derive(Debug, Default)]
pub struct TitleTracker {
    shown_place: Option<String>,
    candidate: Option<(String, i64)>,
    title: Option<TitleView>,
    seq: u64,
}

impl TitleTracker {
    /// `path` is the location hierarchy, outermost first. While in quantum travel no title shows.
    pub fn update(&mut self, path: &[String], traveling: bool, now_ms: i64) {
        if self.title.as_ref().is_some_and(|t| t.until_ms <= now_ms) {
            self.title = None;
        }
        let Some(place) = path.last().filter(|_| path.len() >= 2 && !traveling) else {
            self.candidate = None;
            return;
        };
        if self.shown_place.as_deref() == Some(place.as_str()) {
            self.candidate = None;
            return;
        }
        match &self.candidate {
            Some((c, since)) if c == place => {
                if now_ms - since >= TITLE_SETTLE_MS {
                    self.seq += 1;
                    let sub = path[..path.len() - 1]
                        .iter()
                        .rev()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" · ");
                    self.title = Some(TitleView {
                        seq: self.seq,
                        place: place.clone(),
                        sub,
                        until_ms: now_ms + TITLE_MS,
                    });
                    self.shown_place = Some(place.clone());
                    self.candidate = None;
                }
            }
            _ => self.candidate = Some((place.clone(), now_ms)),
        }
    }

    #[must_use]
    pub fn view(&self) -> Option<&TitleView> {
        self.title.as_ref()
    }

    /// A new session: the first place shows its title again.
    pub fn reset(&mut self) {
        *self = Self {
            seq: self.seq,
            ..Self::default()
        };
    }
}

// ---------- Ranges ----------

/// Time and distance left, worked out from the rate things are used.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeView {
    /// Hydrogen fuel 0..100 and seconds left at the current burn.
    pub fuel: Option<f32>,
    pub fuel_seconds: Option<f64>,
    /// Metres at the current speed and burn.
    pub fuel_range_m: Option<f64>,
    /// Quantum fuel 0..100 and metres of quantum travel left.
    pub quantum_fuel: Option<f32>,
    pub quantum_range_m: Option<f64>,
    /// Blood oxygen 0..100 and seconds until it runs out at the current rate.
    pub oxygen: Option<f32>,
    pub oxygen_seconds: Option<f64>,
    /// The air around the player isn't breathable and their oxygen is falling.
    pub suffocating: bool,
    /// The ship's power came on in the last few seconds: fuel readings may not have settled,
    /// so fuel alerts wait.
    #[serde(skip)]
    pub settling: bool,
}

/// Seconds after the engines come on before fuel alerts may show.
pub const POWER_SETTLE_S: f64 = 5.0;

#[derive(Debug)]
pub struct RangeTracker {
    fuel: RateTracker,
    quantum: RateTracker,
    oxygen: RateTracker,
    last_remaining: Option<f64>,
    travelled: f64,
    /// When the ship's engines came on (seconds), while they stay on.
    powered_since: Option<f64>,
    view: RangeView,
}

impl Default for RangeTracker {
    fn default() -> Self {
        Self {
            fuel: RateTracker::new(30.0),
            // Quantum fuel per metre, over the last 1,000 Gm of travel.
            quantum: RateTracker::new(1.0e12),
            oxygen: RateTracker::new(20.0),
            last_remaining: None,
            travelled: 0.0,
            powered_since: None,
            view: RangeView::default(),
        }
    }
}

impl RangeTracker {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    pub fn update(&mut self, frame: &TelemetryStreamResponse, now_ms: i64) {
        let t = now_ms as f64 / 1000.0;
        let mut view = RangeView::default();

        let vehicle = frame.vehicle.as_ref().and_then(|v| v.state.as_ref());
        let instruments = vehicle
            .and_then(|v| v.flight.as_ref())
            .and_then(|f| f.instruments.as_ref());
        // A ship whose engines are off reads empty tanks (even with the reactor on): show no fuel
        // at all until the engines run. Without power data (older builds), treat them as on.
        let powered = vehicle.and_then(|v| v.power.as_ref()).is_none_or(|p| p.powerplants && p.engines);
        if powered && instruments.is_some() {
            let since = *self.powered_since.get_or_insert(t);
            view.settling = t - since < POWER_SETTLE_S;
        } else {
            self.powered_since = None;
        }
        if let Some(i) = instruments.filter(|_| powered) {
            self.fuel.push(t, f64::from(i.hydrogen_fuel));
            view.fuel = Some(i.hydrogen_fuel * 100.0);
            view.fuel_seconds = self.fuel.until_empty();
            view.fuel_range_m = view
                .fuel_seconds
                .filter(|_| i.speed > 1.0)
                .map(|s| s * f64::from(i.speed));
            if let Some(q) = i.quantum_fuel {
                view.quantum_fuel = Some(q * 100.0);
                // Distance travelled in quantum, from the remaining distance going down.
                let remaining = vehicle
                    .and_then(|v| v.quantum_travel.as_ref())
                    .and_then(|qt| qt.remaining_distance_m);
                if let (Some(before), Some(now)) = (self.last_remaining, remaining) {
                    if now < before {
                        self.travelled += before - now;
                        self.quantum.push(self.travelled, f64::from(q));
                    }
                }
                self.last_remaining = remaining;
                view.quantum_range_m = self.quantum.until_empty();
            }
        } else {
            self.fuel.clear();
            self.last_remaining = None;
        }

        let actor = frame.actor.as_ref();
        if let Some(oxygen) = actor
            .and_then(|a| a.vitals.as_ref())
            .and_then(|v| percent(v.oxygen.as_ref()))
        {
            self.oxygen.push(t, f64::from(oxygen) / 100.0);
            view.oxygen = Some(oxygen);
            view.oxygen_seconds = self.oxygen.until_empty();
            let unbreathable = actor
                .and_then(|a| a.environment.as_ref())
                .is_some_and(|e| !e.breathable_atmosphere);
            // Losing at least 1% a second in air that can't be breathed: helmet off.
            view.suffocating = unbreathable && self.oxygen.rate().is_some_and(|r| r <= -0.01);
        } else {
            self.oxygen.clear();
        }
        self.view = view;
    }

    #[must_use]
    pub fn view(&self) -> &RangeView {
        &self.view
    }

    /// Warnings for values at or below `warn_percent`, and the helmet warning.
    #[must_use]
    pub fn alerts(&self, warn_percent: f32) -> Vec<Alert> {
        let v = &self.view;
        let mut alerts = Vec::new();
        let low = |x: Option<f32>| x.is_some_and(|x| x <= warn_percent);
        let fuel_low = |x: Option<f32>| !v.settling && low(x);
        if v.suffocating {
            alerts.push(Alert {
                id: AlertId::HelmetOff,
                level: Level::Danger,
                text: "Oxygen falling · put your helmet on".into(),
                short: "HELMET".into(),
            });
        } else if low(v.oxygen) {
            alerts.push(Alert {
                id: AlertId::OxygenLow,
                level: Level::Danger,
                text: match v.oxygen_seconds {
                    Some(s) => format!("Oxygen {:.0}% · {} left", v.oxygen.unwrap_or(0.0), duration(s)),
                    None => format!("Oxygen {:.0}%", v.oxygen.unwrap_or(0.0)),
                },
                short: match v.oxygen_seconds {
                    Some(s) => format!("O2 {}", short_duration(s)),
                    None => format!("O2 {:.0}%", v.oxygen.unwrap_or(0.0)),
                },
            });
        }
        if fuel_low(v.fuel) {
            let mut text = format!("Fuel {:.0}%", v.fuel.unwrap_or(0.0));
            if let Some(s) = v.fuel_seconds {
                text.push_str(&format!(" · {} at this burn", duration(s)));
            }
            if let Some(m) = v.fuel_range_m {
                text.push_str(&format!(" · {}", distance(m)));
            }
            alerts.push(Alert {
                id: AlertId::FuelLow,
                level: level_for(v.fuel, warn_percent),
                text,
                short: match v.fuel_seconds {
                    Some(s) => format!("FUEL {}", short_duration(s)),
                    None => format!("FUEL {:.0}%", v.fuel.unwrap_or(0.0)),
                },
            });
        }
        if fuel_low(v.quantum_fuel) {
            let mut text = format!("Quantum fuel {:.0}%", v.quantum_fuel.unwrap_or(0.0));
            if let Some(m) = v.quantum_range_m {
                text.push_str(&format!(" · ≈{} of jumps", distance(m)));
            }
            alerts.push(Alert {
                id: AlertId::QuantumFuelLow,
                level: level_for(v.quantum_fuel, warn_percent),
                text,
                short: format!("QT FUEL {:.0}%", v.quantum_fuel.unwrap_or(0.0)),
            });
        }
        alerts
    }
}

/// Orange at the warning level, red at half of it.
fn level_for(value: Option<f32>, warn_percent: f32) -> Level {
    if value.is_some_and(|x| x <= warn_percent / 2.0) {
        Level::Danger
    } else {
        Level::Caution
    }
}

/// `754.0` → `"12:34"`, `5000.0` → `"1:23:20"`.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn duration(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// A rough time for minimal mode: "45s", "12m", "1h05".
#[must_use]
pub fn short_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    match total {
        0..60 => format!("{total}s"),
        60..3600 => format!("{}m", total / 60),
        _ => format!("{}h{:02}", total / 3600, (total % 3600) / 60),
    }
}

/// Metres in the game's units: m, km, Mm, Gm.
#[must_use]
pub fn distance(m: f64) -> String {
    let (value, unit) = if m >= 1.0e9 {
        (m / 1.0e9, "Gm")
    } else if m >= 1.0e6 {
        (m / 1.0e6, "Mm")
    } else if m >= 1.0e3 {
        (m / 1.0e3, "km")
    } else {
        (m, "m")
    };
    if value >= 100.0 {
        format!("{value:.0} {unit}")
    } else {
        format!("{value:.1} {unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{
        ActorContract, ActorEnvironment, ActorFrame, ActorState, ActorVitals, ContractObjective,
        GameDebugInfo, GameFrame, NetworkStats, VehicleFlight, VehicleFlightInstruments, VehicleFrame,
        VehicleState,
    };

    fn gauge(current: f32) -> Option<Gauge> {
        Some(Gauge { current, max: 100.0 })
    }

    fn actor(oxygen: f32, breathable: bool) -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            actor: Some(ActorFrame {
                vitals: Some(ActorVitals {
                    health: gauge(100.0),
                    oxygen: gauge(oxygen),
                    hunger: gauge(20.0),
                    thirst: gauge(80.0),
                    body_temperature: Some(Gauge { current: 37.0, max: 45.0 }),
                    ..ActorVitals::default()
                }),
                environment: Some(ActorEnvironment {
                    breathable_atmosphere: breathable,
                    ..ActorEnvironment::default()
                }),
                state: Some(ActorState::default()),
            }),
            ..TelemetryStreamResponse::default()
        }
    }

    #[test]
    fn short_durations() {
        assert_eq!(short_duration(42.0), "42s");
        assert_eq!(short_duration(12.0 * 60.0 + 5.0), "12m");
        assert_eq!(short_duration(3900.0), "1h05");
    }

    #[test]
    fn vitals_flag_low_values() {
        let v = VitalsView::from_frame(&actor(100.0, true), 25.0).unwrap();
        assert_eq!(v.low, vec!["hunger"]);
        assert_eq!(v.health, Some(100.0));
    }

    #[test]
    fn helmet_off_in_bad_air() {
        let mut r = RangeTracker::default();
        for s in 0..=10_i32 {
            r.update(&actor(100.0 - 3.0 * s as f32, false), i64::from(s) * 1000);
        }
        assert!(r.view().suffocating);
        assert_eq!(r.alerts(40.0)[0].id, AlertId::HelmetOff);
        let mut r = RangeTracker::default();
        for s in 0..=10_i32 {
            r.update(&actor(100.0 - 3.0 * s as f32, true), i64::from(s) * 1000);
        }
        assert!(!r.view().suffocating);
    }

    fn ship(fuel: f32, quantum: f32, remaining: f64) -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            vehicle: Some(VehicleFrame {
                state: Some(VehicleState {
                    flight: Some(VehicleFlight {
                        instruments: Some(VehicleFlightInstruments {
                            speed: 100.0,
                            hydrogen_fuel: fuel,
                            quantum_fuel: Some(quantum),
                            ..VehicleFlightInstruments::default()
                        }),
                        ..VehicleFlight::default()
                    }),
                    quantum_travel: Some(sc_telemetry_proto::v1::VehicleQuantumTravel {
                        remaining_distance_m: Some(remaining),
                        ..Default::default()
                    }),
                    ..VehicleState::default()
                }),
            }),
            ..TelemetryStreamResponse::default()
        }
    }

    fn powered(on: bool) -> TelemetryStreamResponse {
        let mut f = ship(0.0, 0.0, 0.0);
        if let Some(state) = f.vehicle.as_mut().and_then(|v| v.state.as_mut()) {
            state.power = Some(sc_telemetry_proto::v1::VehiclePowerState { powerplants: true, engines: on, ..Default::default() });
        }
        f
    }

    #[test]
    fn no_fuel_alerts_while_the_ship_is_off_or_just_powered_on() {
        let mut r = RangeTracker::default();
        r.update(&powered(false), 0);
        assert_eq!(r.view().fuel, None, "engines off (reactor on) shows no fuel");
        assert!(r.alerts(40.0).is_empty());
        r.update(&powered(true), 10_000);
        r.update(&powered(true), 13_000);
        assert!(r.alerts(40.0).is_empty(), "readings settle for {POWER_SETTLE_S} s");
        r.update(&powered(true), 15_500);
        assert!(r.alerts(40.0).iter().any(|a| a.id == AlertId::FuelLow), "really empty once settled");
        r.update(&powered(false), 16_000);
        assert!(r.alerts(40.0).is_empty());
    }

    #[test]
    fn fuel_and_quantum_ranges() {
        let mut r = RangeTracker::default();
        for s in 0..=30_i32 {
            // 1% hydrogen a second; 1% quantum fuel per 10 Gm.
            let gm = 1.0e9 * f64::from(s) * 10.0;
            r.update(&ship(0.35 - 0.001 * s as f32, 0.30 - 0.005 * s as f32, 1.0e12 - gm), i64::from(s) * 1000);
        }
        let v = r.view().clone();
        assert!((v.fuel_seconds.unwrap() - 320.0).abs() < 2.0, "{v:?}");
        assert!(v.fuel_range_m.unwrap() > 30_000.0);
        assert!((v.quantum_range_m.unwrap() / 1.0e9 - 300.0).abs() < 5.0, "{v:?}");
        let alerts = r.alerts(40.0);
        assert!(alerts.iter().any(|a| a.id == AlertId::FuelLow));
        assert!(alerts.iter().any(|a| a.id == AlertId::QuantumFuelLow && a.level == Level::Danger));
        assert!(r.alerts(10.0).is_empty());
    }

    #[test]
    fn contract_details_are_kept_between_revisions() {
        let mut c = ContractTracker::default();
        let mut frame = actor(100.0, true);
        let state = frame.actor.as_mut().unwrap().state.as_mut().unwrap();
        state.tracked_contract = Some(ActorContract {
            revision: 1,
            details: Some(ContractDetails {
                title: "Deliver cargo".into(),
                current_objective: Some(ContractObjective { text: "Deliver 3/5 boxes".into() }),
                objectives_completed: 1,
                objectives_total: 3,
                ends_at_unix_ms: Some(1_000_000),
                ..ContractDetails::default()
            }),
        });
        c.update(&frame);
        let state = frame.actor.as_mut().unwrap().state.as_mut().unwrap();
        state.tracked_contract.as_mut().unwrap().details = None;
        c.update(&frame);
        assert_eq!(c.view().unwrap().title, "Deliver cargo");
        frame.actor.as_mut().unwrap().state.as_mut().unwrap().tracked_contract = None;
        c.update(&frame);
        assert!(c.view().is_none());
    }

    #[test]
    fn deadline_steps() {
        assert_eq!(deadline_level(11 * 60_000), Level::Info);
        assert_eq!(deadline_level(9 * 60_000), Level::Good);
        assert_eq!(deadline_level(4 * 60_000), Level::Caution);
        assert_eq!(deadline_level(30_000), Level::Danger);
    }

    #[test]
    fn title_after_the_place_settles() {
        let mut t = TitleTracker::default();
        let path: Vec<String> = ["Stanton", "Hurston", "Lorville"].iter().map(|s| (*s).to_owned()).collect();
        t.update(&path, false, 0);
        assert!(t.view().is_none());
        t.update(&path, false, 2_500);
        let title = t.view().unwrap();
        assert_eq!(title.place, "Lorville");
        assert_eq!(title.sub, "Hurston · Stanton");
        t.update(&path, false, 9_000);
        assert!(t.view().is_none());
        t.update(&path, false, 20_000);
        assert!(t.view().is_none(), "same place: no second title");
        t.update(&path[..1], true, 21_000);
        assert!(t.view().is_none());
    }

    #[test]
    fn perf_only_with_debug_info() {
        let mut frame = TelemetryStreamResponse::default();
        assert!(PerfView::from_frame(&frame).is_none());
        frame.game = Some(GameFrame {
            debug: Some(GameDebugInfo {
                fps: 60.0,
                network: Some(NetworkStats { ping_ms: 40.0, ..NetworkStats::default() }),
                shard_name: Some("EU 042".into()),
                ..GameDebugInfo::default()
            }),
            ..GameFrame::default()
        });
        let p = PerfView::from_frame(&frame).unwrap();
        assert_eq!(p.ping_ms, Some(40.0));
        assert_eq!(p.shard.as_deref(), Some("EU 042"));
    }

    #[test]
    fn formats() {
        assert_eq!(duration(754.0), "12:34");
        assert_eq!(duration(5000.0), "1:23:20");
        assert_eq!(distance(12_600_000_000.0), "12.6 Gm");
        assert_eq!(distance(950.0), "950 m");
    }
}
