//! The overlay's logic, kept apart from the UI so it can be tested without a window.
//!
//! [`HudCore`] takes telemetry frames and gives a [`HudSnapshot`]: the context, the location,
//! the quantum panel or on-foot timer, the arrival banner, alerts, toasts and the ship.

pub mod alerts;
pub mod context;
pub mod death;
pub mod events;
pub mod gamelog;
pub mod hauling;
pub mod holdplan;
pub mod panels;
pub mod playtime;
pub mod passphrase;
pub mod quantum;
pub mod rates;
pub mod scenario;
pub mod session;
pub mod starmap;
pub mod theme;
pub mod toggles;
pub mod trade;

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
    /// Hauling contracts merged into stops, while any are accepted.
    pub hauling: Option<hauling::HaulingView>,
    /// Nearest refuel/repair, while piloting and the star map is loaded.
    pub nearest_services: Option<starmap::Nearest>,
    /// Where each hauling contract's cargo goes in the ship's grids.
    pub hold: Option<holdplan::HoldPlan>,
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
    vitals_low_percent: f32,
    session: session::SessionTracker,
    hauling: hauling::HaulingTracker,
    /// Contract payouts minus upkeep when the hauling run began.
    run_baseline: i64,
    last_next_stop: Option<String>,
    /// Star map from the player's game files, once read.
    starmap: Option<starmap::StarMap>,
    death: death::DeathTracker,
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
            vitals_low_percent: panels::VITALS_LOW_DEFAULT,
            session: session::SessionTracker::default(),
            hauling: hauling::HaulingTracker::default(),
            run_baseline: 0,
            last_next_stop: None,
            starmap: None,
            death: death::DeathTracker::default(),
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
        self.vitals = VitalsView::from_frame(frame, self.vitals_low_percent);
        self.track_death(frame, now);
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
        let ops = matches!(
            mode,
            Some(OperatorMode::Mining | OperatorMode::Salvage | OperatorMode::Scanning)
        );
        let balance = frame.actor.as_ref().and_then(|a| a.state.as_ref()).map(|s| s.uec_balance);
        self.session.frame(now, session::activity(context, ops), balance);
        let fresh = self.events.take_fresh();
        self.session.toasts(&fresh, now);
        self.hauling.location(&self.location);
        if self.hauling.mark_run_start(now) {
            self.run_baseline = run_money(&self.session.peek());
        }
        let next = self.hauling.view_with_map(&self.location, self.starmap.as_ref()).and_then(|v| v.next);
        if next != self.last_next_stop {
            if let (Some(_), Some(place)) = (&self.last_next_stop, &next) {
                self.events
                    .notify(now, events::ToastKind::NextStop, alerts::Level::Good, format!("Next stop: {place}"));
            }
            self.last_next_stop = next;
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

    /// A line from the game log.
    fn track_death(&mut self, frame: &TelemetryStreamResponse, now: i64) {
        let ship = self.ship.as_ref().map(|s| (s.class_name.as_str(), s.name.as_str()));
        let oxygen = self.vitals.as_ref().and_then(|v| v.oxygen).filter(|_| {
            // Not the frame of death itself, where every gauge may read zero.
            self.vitals.as_ref().and_then(|v| v.health).is_none_or(|h| h > 0.0)
        });
        self.death.frame(ship, oxygen);
        let died = frame
            .events
            .as_ref()
            .is_some_and(|e| e.events.iter().any(|ev| ev.r#type() == sc_telemetry_proto::v1::game_event::GameEventType::ActorDead));
        if died {
            self.death.died(now);
        }
        if let Some(cause) = self.death.take_cause(now) {
            self.events.notify_death(now, cause.text, cause.safe_text);
        }
    }

    pub fn log_line(&mut self, line: &gamelog::LogLine) {
        self.death.log(line.time_ms, &line.event);
        self.session.log(line.time_ms, &line.event);
        self.hauling.log(&line.event);
    }

    fn hauling_view(&self) -> Option<hauling::HaulingView> {
        let mut view = self.hauling.view_with_map(&self.location, self.starmap.as_ref())?;
        if let Some(start) = self.hauling.run_started_ms() {
            view.profit = run_money(&self.session.peek()) - self.run_baseline;
            view.run_ms = (self.quantum.now_ms() - start).max(0);
            if view.run_ms >= 5 * 60_000 {
                view.per_hour = Some(view.profit as f64 / (view.run_ms as f64 / 3_600_000.0));
            }
        }
        Some(view)
    }

    /// The hold plan for the cargo still aboard or to load, last delivery deepest.
    fn hold_plan(&self, view: Option<&hauling::HaulingView>) -> Option<holdplan::HoldPlan> {
        let view = view?;
        let ship = self.starmap.as_ref()?.hold(&self.ship.as_ref()?.class_name)?;
        // Delivery order: the first open drop-off of each contract along the route.
        let first_drop = |letter: char| {
            view.stops
                .iter()
                .position(|s| s.actions.iter().any(|a| a.letter == letter && !a.pickup && !a.done))
                .unwrap_or(usize::MAX)
        };
        let mut loads: Vec<(usize, holdplan::Load)> = view
            .contracts
            .iter()
            .filter(|c| c.scu > c.delivered)
            .map(|c| (first_drop(c.letter), holdplan::Load { letter: c.letter, color: c.color.clone(), scu: c.scu - c.delivered }))
            .collect();
        loads.sort_by_key(|(at, _)| *at);
        let loads: Vec<holdplan::Load> = loads.into_iter().map(|(_, l)| l).collect();
        (!loads.is_empty()).then(|| holdplan::plan(ship, &loads))
    }

    /// Which game toggles are on now (action name → on), from the newest vehicle frame.
    #[must_use]
    pub fn toggle_states(&self) -> std::collections::BTreeMap<&'static str, bool> {
        self.alerts_frame.as_ref().map(toggles::states).unwrap_or_default()
    }

    /// The session so far.
    #[must_use]
    pub fn session_recap(&self) -> Option<session::Recap> {
        self.session.active().then(|| self.session.peek())
    }

    /// Ends the session (the game closed) and gives its recap.
    pub fn finish_session(&mut self) -> Option<session::Recap> {
        self.session.finish()
    }

    /// The star map read from the game files (see the `gamedata` crate).
    pub fn set_starmap(&mut self, map: starmap::StarMap) {
        self.starmap = Some(map);
    }

    /// Range warnings show at or below this percentage (fuel, quantum fuel, oxygen).
    pub fn set_range_warn_percent(&mut self, percent: f32) {
        self.range_warn_percent = percent.clamp(5.0, 90.0);
    }

    /// On-foot vitals (health, oxygen, food, drink) count as low at or below this percentage.
    pub fn set_vitals_low_percent(&mut self, percent: f32) {
        self.vitals_low_percent = percent.clamp(5.0, 95.0);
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
                    short: format!("ENDS {}", panels::duration(left as f64 / 1000.0)),
                });
            }
        }
        let hauling = self.hauling_view();
        if let (Some(view), Some(q)) = (&hauling, &quantum) {
            let open = view.stops.iter().filter(|s| !s.done);
            let to_stop = open.clone().any(|s| hauling::same_place(&s.place, &q.destination));
            if !to_stop && !q.destination.is_empty() {
                if let Some(next) = &view.next {
                    alerts.push(Alert {
                        id: alerts::AlertId::WrongDestination,
                        level: alerts::Level::Caution,
                        text: format!("Heading to {} · next stop is {next}", q.destination),
                        short: format!("NEXT {next}"),
                    });
                }
            }
        }
        let nearest_services = (self.context == Context::Pilot)
            .then(|| self.starmap.as_ref()?.nearest_services(&self.location))
            .flatten();
        if let Some(near) = &nearest_services {
            if let Some(fuel) = alerts.iter_mut().find(|a| a.id == alerts::AlertId::FuelLow) {
                fuel.text = format!("{} · refuel at {} ({})", fuel.text, near.name, near.distance);
            }
        }
        alerts.sort_by_key(|a| std::cmp::Reverse(a.level));
        let hold = self.hold_plan(hauling.as_ref());
        HudSnapshot {
            nearest_services,
            hold,
            alerts,
            toasts: self.events.toasts().to_vec(),
            ship: self.ship.clone(),
            vitals: self.vitals.clone(),
            contract,
            place: self.place.clone(),
            perf: self.perf.clone(),
            title: self.title.view().cloned(),
            ranges: self.ranges.view().clone(),
            hauling,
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

/// Contract payouts plus upkeep (negative): the money a hauling run makes.
fn run_money(recap: &session::Recap) -> i64 {
    [session::Earning::Contracts, session::Earning::Upkeep]
        .iter()
        .filter_map(|k| recap.earnings.get(k))
        .sum()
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
        for t in &mut self.toasts {
            if let Some(safe) = t.safe_text.take() {
                t.text = safe;
            }
        }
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
        if let Some(h) = self.hauling.as_mut() {
            for (i, stop) in h.stops.iter_mut().enumerate() {
                if h.next.as_deref() == Some(stop.place.as_str()) {
                    h.next = Some(format!("Stop {}", i + 1));
                }
                stop.place = format!("Stop {}", i + 1);
            }
        }
        self.alerts.retain(|a| a.id != alerts::AlertId::WrongDestination);
        self.nearest_services = None;
        for alert in self.alerts.iter_mut().filter(|a| a.id == alerts::AlertId::FuelLow) {
            if let Some(cut) = alert.text.find(" · refuel at ") {
                alert.text.truncate(cut);
            }
        }
        for toast in &mut self.toasts {
            match toast.kind {
                events::ToastKind::Jurisdiction => toast.text = "Entered a new jurisdiction".into(),
                events::ToastKind::QuantumArrival => toast.text = "Arrived".into(),
                events::ToastKind::NextStop => toast.text = "Next stop".into(),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_refuel_while_piloting() {
        let mut core = HudCore::default();
        core.set_starmap(starmap::sample());
        let mut seen = false;
        for frame in scenario::quantum_seat_leave() {
            core.absorb(&frame, 0);
            let mut snap = core.snapshot();
            if snap.context != Context::Pilot {
                assert!(snap.nearest_services.is_none());
            } else if snap.nearest_services.is_some() {
                seen = true;
                snap.redact();
                assert!(snap.nearest_services.is_none());
            }
        }
        assert!(seen, "the mock flies near places the sample map knows");
    }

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

    #[test]
    fn mock_session_recap() {
        let mut core = HudCore::default();
        let mut lines = scenario::log_lines().into_iter().peekable();
        let mut saw_hauling = false;
        for (i, frame) in scenario::quantum_seat_leave().iter().enumerate() {
            core.absorb(frame, 0);
            let t = i as i64 * scenario::FRAME_MS / 1000;
            if t == 60 {
                let snap = core.snapshot();
                let view = snap.hauling.expect("hauling contract");
                assert_eq!(view.next.as_deref(), Some("Everus Harbor"));
                assert_eq!(view.contracts[0].scu, 2);
                assert!(snap.alerts.iter().all(|a| a.id != alerts::AlertId::WrongDestination));
                saw_hauling = true;
            }
            while let Some((_, line)) = lines.next_if(|(s, _)| *s <= t) {
                let parsed = gamelog::parse(&line).expect("mock lines parse");
                core.log_line(&parsed);
            }
        }
        assert!(saw_hauling);
        let snap = core.snapshot();
        let left = snap.hauling.expect("contract B is still open");
        assert_eq!(left.contracts.len(), 1, "contract A completed");
        let recap = core.finish_session().unwrap();
        assert_eq!(recap.earnings.get(&session::Earning::Contracts), Some(&12_500));
        assert_eq!(recap.contracts_completed, 1);
        assert_eq!((recap.deaths, recap.downs, recap.jumps), (1, 1, 1));
        assert!(recap.activity.contains_key("Piloting"));
        assert!(recap.activity.contains_key("On foot"));
        assert!(core.session_recap().is_none());
    }
}
