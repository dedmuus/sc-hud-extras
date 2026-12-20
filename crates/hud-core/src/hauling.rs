//! Hauling mode: every accepted cargo contract from Game.log, merged into one list of stops.
//!
//! Deliveries come from the game's objective notifications ("Deliver 0/39 SCU of Iron to
//! Port Tressler"). Pick-up places come from the hauling objective lines the game writes
//! when it creates a contract's cargo, matched to the delivery by the cargo id in both
//! objective ids. A pick-up is ticked once the player has been at that place; a drop-off when
//! the game says the objective is complete.

use std::collections::{BTreeMap, BTreeSet};
use crate::starmap::StarMap;

use serde::Serialize;

use crate::gamelog::LogEvent;

/// Contract colours, by letter (A, B, C, …). Our own picks, readable on dark backgrounds.
const COLORS: &[&str] = &["#39e6ff", "#ffb03a", "#9dff5c", "#ff6fb5", "#b58cff", "#ffe45c", "#5cffc8", "#ff8a5c"];

#[derive(Clone, Debug, PartialEq, Eq)]
struct Delivery {
    /// The game's objective id, `dropoff_<cargo>_<n>`.
    objective: String,
    commodity: String,
    done: u32,
    total: u32,
    /// Counted in SCU (else in items, like "6 Decari Pod").
    scu: bool,
    to: String,
    from: Option<String>,
    complete: bool,
}

#[derive(Clone, Debug)]
struct Contract {
    mission: String,
    title: String,
    letter: char,
    deliveries: Vec<Delivery>,
}

/// One thing to do at a stop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopAction {
    pub letter: char,
    pub color: String,
    pub pickup: bool,
    pub commodity: String,
    /// What is left to move.
    pub amount: u32,
    pub scu: bool,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stop {
    pub place: String,
    pub actions: Vec<StopAction>,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractSummary {
    pub letter: char,
    pub color: String,
    pub title: String,
    pub scu: u32,
    pub delivered: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HaulingView {
    pub contracts: Vec<ContractSummary>,
    /// In route order: open stops first, then finished ones.
    pub stops: Vec<Stop>,
    pub next: Option<String>,
    /// Contract payouts minus upkeep since the run began, in aUEC.
    pub profit: i64,
    pub per_hour: Option<f64>,
    pub run_ms: i64,
}

/// "Deliver 0/39 SCU of Construction Pieces to CRU-L1 Ambitious Dream Station" →
/// (commodity, done, total, scu, place).
fn parse_delivery(text: &str) -> Option<(String, u32, u32, bool, String)> {
    let rest = text.strip_prefix("Deliver ")?;
    let (count, rest) = rest.split_once(' ')?;
    let (done, total) = count.split_once('/')?;
    let (done, total) = (done.parse().ok()?, total.parse().ok()?);
    let (scu, rest) = match rest.strip_prefix("SCU of ") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let (commodity, place) = rest.rsplit_once(" to ")?;
    Some((commodity.trim().to_owned(), done, total, scu, place.trim().to_owned()))
}

/// The cargo key in both objective-id forms: `dropoff_<cargo>_<n>` and
/// `d_<hash>_<cargo>_<-1|0>_<n>`.
fn cargo_key(objective: &str) -> Option<String> {
    let parts: Vec<&str> = objective.split('_').collect();
    match parts.as_slice() {
        ["dropoff", cargo, n] => Some(format!("{cargo}_{n}")),
        ["d", _, cargo, _, n] => Some(format!("{cargo}_{n}")),
        _ => None,
    }
}

/// Lower-case letters and digits only, for matching place names from different sources.
#[must_use]
pub fn normalise(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// Whether two place names mean the same place ("NB Int. Spaceport" and "New Babbage
/// Interstellar Spaceport" don't; "Port Tressler" and "port tressler" do).
#[must_use]
pub fn same_place(a: &str, b: &str) -> bool {
    let (a, b) = (normalise(a), normalise(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

#[derive(Debug, Default)]
pub struct HaulingTracker {
    contracts: Vec<Contract>,
    /// Pick-up place per cargo key.
    pickups: BTreeMap<String, String>,
    /// Places the player has been since each contract was accepted (normalised).
    visited: BTreeSet<String>,
    next_letter: u8,
    run_started_ms: Option<i64>,
}

impl HaulingTracker {
    pub fn log(&mut self, event: &LogEvent) {
        match event {
            LogEvent::ContractAccepted { mission, title } => {
                self.contract(mission).title.clone_from(title);
            }
            LogEvent::NewObjective { mission, objective, text } => {
                let Some((commodity, done, total, scu, to)) = parse_delivery(text) else {
                    return;
                };
                let from = cargo_key(objective).and_then(|k| self.pickups.get(&k).cloned());
                let contract = self.contract(mission);
                match contract.deliveries.iter_mut().find(|d| d.objective == *objective) {
                    Some(d) => {
                        d.done = done;
                        d.total = total;
                        d.to = to;
                    }
                    None => contract.deliveries.push(Delivery {
                        objective: objective.clone(),
                        commodity,
                        done,
                        total,
                        scu,
                        to,
                        from,
                        complete: false,
                    }),
                }
            }
            LogEvent::ObjectiveCompleted { mission, objective, text } => {
                let parsed = parse_delivery(text);
                if let Some(c) = self.contracts.iter_mut().find(|c| c.mission == *mission) {
                    for d in &mut c.deliveries {
                        let same = d.objective == *objective
                            || parsed.as_ref().is_some_and(|p| p.0 == d.commodity && p.4 == d.to);
                        if same {
                            d.complete = true;
                            d.done = d.total;
                        }
                    }
                }
            }
            LogEvent::ContractCompleted { mission, .. }
            | LogEvent::ContractFailed { mission, .. }
            | LogEvent::MissionEnded { mission, .. } => {
                self.contracts.retain(|c| c.mission != *mission);
            }
            LogEvent::HaulingStop { pickup: true, place, objective, .. } => {
                if let Some(key) = cargo_key(objective) {
                    for d in self.contracts.iter_mut().flat_map(|c| c.deliveries.iter_mut()) {
                        if cargo_key(&d.objective).as_ref() == Some(&key) {
                            d.from = Some(place.clone());
                        }
                    }
                    self.pickups.insert(key, place.clone());
                }
            }
            _ => {}
        }
        if self.has_cargo() {
            self.run_started_ms.get_or_insert(0);
        } else {
            self.run_started_ms = None;
            self.visited.clear();
        }
    }

    fn contract(&mut self, mission: &str) -> &mut Contract {
        if let Some(i) = self.contracts.iter().position(|c| c.mission == mission) {
            return &mut self.contracts[i];
        }
        let letter = char::from(b'A' + self.next_letter % 26);
        self.next_letter += 1;
        self.contracts.push(Contract {
            mission: mission.to_owned(),
            title: "Contract".to_owned(),
            letter,
            deliveries: Vec::new(),
        });
        self.contracts.last_mut().expect("just pushed")
    }

    /// Any accepted contract carries cargo.
    #[must_use]
    pub fn has_cargo(&self) -> bool {
        self.contracts.iter().any(|c| !c.deliveries.is_empty())
    }

    /// The run began (first cargo contract), so profit per hour can start: `now_ms` is the
    /// game time. Returns true the first time.
    pub fn mark_run_start(&mut self, now_ms: i64) -> bool {
        if self.run_started_ms == Some(0) {
            self.run_started_ms = Some(now_ms);
            return true;
        }
        false
    }

    #[must_use]
    pub fn run_started_ms(&self) -> Option<i64> {
        self.run_started_ms.filter(|&t| t > 0)
    }

    /// The player's location, outermost first. Pick-ups there count as loaded.
    pub fn location(&mut self, path: &[String]) {
        if !self.has_cargo() {
            return;
        }
        for name in path.iter().skip(1) {
            let n = normalise(name);
            if !n.is_empty() {
                self.visited.insert(n);
            }
        }
    }

    fn visited(&self, place: &str) -> bool {
        self.visited.iter().any(|v| same_place(v, place))
    }

    /// The stops in route order, contract summaries and the next stop.
    #[must_use]
    pub fn view(&self, here: &[String]) -> Option<HaulingView> {
        self.view_with_map(here, None)
    }

    /// [`Self::view`], with stops ordered by distance when the star map knows the places.
    #[must_use]
    pub fn view_with_map(&self, here: &[String], map: Option<&StarMap>) -> Option<HaulingView> {
        if !self.has_cargo() {
            return None;
        }
        let mut stops: Vec<Stop> = Vec::new();
        let mut add = |place: &str, action: StopAction| {
            match stops.iter_mut().find(|s| same_place(&s.place, place)) {
                Some(stop) => stop.actions.push(action),
                None => stops.push(Stop { place: place.to_owned(), actions: vec![action], done: false }),
            }
        };
        let mut contracts = Vec::new();
        for c in &self.contracts {
            if c.deliveries.is_empty() {
                continue;
            }
            let color = COLORS[usize::from(c.letter as u8 - b'A') % COLORS.len()].to_owned();
            for d in &c.deliveries {
                let delivered = d.complete || d.done >= d.total;
                let left = d.total.saturating_sub(d.done);
                if let Some(from) = &d.from {
                    add(from, StopAction {
                        letter: c.letter,
                        color: color.clone(),
                        pickup: true,
                        commodity: d.commodity.clone(),
                        amount: if delivered { d.total } else { left },
                        scu: d.scu,
                        done: delivered || d.done > 0 || self.visited(from),
                    });
                }
                add(&d.to, StopAction {
                    letter: c.letter,
                    color: color.clone(),
                    pickup: false,
                    commodity: d.commodity.clone(),
                    amount: if delivered { d.total } else { left },
                    scu: d.scu,
                    done: delivered,
                });
            }
            contracts.push(ContractSummary {
                letter: c.letter,
                color,
                title: c.title.clone(),
                scu: c.deliveries.iter().filter(|d| d.scu).map(|d| d.total).sum(),
                delivered: c.deliveries.iter().filter(|d| d.scu).map(|d| d.done).sum(),
            });
        }
        for stop in &mut stops {
            stop.done = stop.actions.iter().all(|a| a.done);
        }
        order(&mut stops, here);
        if let Some(map) = map {
            order_by_distance(&mut stops, here, map);
        }
        let next = stops.iter().find(|s| !s.done).map(|s| s.place.clone());
        Some(HaulingView { contracts, stops, next, ..HaulingView::default() })
    }
}

/// Route order without distances: where the player is first, then stops with cargo to
/// pick up, then drop-offs whose cargo is loaded, most work first; finished stops last.
fn order(stops: &mut [Stop], here: &[String]) {
    let open_pickups: BTreeSet<(char, String)> = stops
        .iter()
        .flat_map(|s| s.actions.iter())
        .filter(|a| a.pickup && !a.done)
        .map(|a| (a.letter, a.commodity.clone()))
        .collect();
    let tier = |s: &Stop| -> u8 {
        if s.done {
            return 3;
        }
        // A drop-off whose cargo isn't loaded yet has to wait for its pick-up.
        let waiting = s
            .actions
            .iter()
            .any(|a| !a.pickup && !a.done && open_pickups.contains(&(a.letter, a.commodity.clone())));
        let pickups = s.actions.iter().any(|a| a.pickup && !a.done);
        let at_here = here.iter().skip(1).any(|h| same_place(h, &s.place));
        if at_here && !waiting {
            0
        } else if pickups || !waiting {
            1
        } else {
            2
        }
    };
    let open = |s: &Stop| s.actions.iter().filter(|a| !a.done).count();
    // Stable sort keeps first-seen order among equals.
    stops.sort_by_key(|s| (tier(s), std::cmp::Reverse(open(s))));
}

/// Reorders the open stops as a nearest-next route from where the player is, never visiting a
/// drop-off before its pick-up. Leaves the order alone unless every open stop is on the map.
fn order_by_distance(stops: &mut Vec<Stop>, here: &[String], map: &StarMap) {
    let Some(start) = map.locate(here) else { return };
    let open: Vec<usize> = (0..stops.len()).filter(|&i| !stops[i].done).collect();
    let Some(positions) = open.iter().map(|&i| map.find(&stops[i].place).map(|p| p.pos)).collect::<Option<Vec<_>>>() else {
        return;
    };
    let mut pending: BTreeSet<(char, String)> = stops
        .iter()
        .flat_map(|s| s.actions.iter())
        .filter(|a| a.pickup && !a.done)
        .map(|a| (a.letter, a.commodity.clone()))
        .collect();
    let mut at = start.pos;
    let mut left: Vec<usize> = (0..open.len()).collect();
    let mut route = Vec::with_capacity(open.len());
    while !left.is_empty() {
        let ready = |k: &usize| {
            !stops[open[*k]].actions.iter().any(|a| !a.pickup && !a.done && pending.contains(&(a.letter, a.commodity.clone())))
        };
        let pick = left
            .iter()
            .copied()
            .filter(ready)
            .min_by(|a, b| dist(at, positions[*a]).total_cmp(&dist(at, positions[*b])))
            // A pick-up the log never named: take the rest as they are.
            .unwrap_or(left[0]);
        left.retain(|&k| k != pick);
        for a in stops[open[pick]].actions.iter().filter(|a| a.pickup) {
            pending.remove(&(a.letter, a.commodity.clone()));
        }
        at = positions[pick];
        route.push(open[pick]);
    }
    let done = (0..stops.len()).filter(|i| stops[*i].done);
    let order: Vec<usize> = route.into_iter().chain(done).collect();
    let mut old: Vec<Option<Stop>> = std::mem::take(stops).into_iter().map(Some).collect();
    stops.extend(order.into_iter().filter_map(|i| old[i].take()));
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(mission: &str, objective: &str, text: &str) -> LogEvent {
        LogEvent::NewObjective { mission: mission.into(), objective: objective.into(), text: text.into() }
    }

    fn pick(place: &str, objective: &str) -> LogEvent {
        LogEvent::HaulingStop {
            pickup: true,
            place: place.into(),
            code: String::new(),
            objective: objective.into(),
            source: "HaulCargo".into(),
        }
    }

    #[test]
    fn parses_deliveries() {
        assert_eq!(
            parse_delivery("Deliver 0/39 SCU of Construction Pieces to CRU-L1 Ambitious Dream Station"),
            Some(("Construction Pieces".into(), 0, 39, true, "CRU-L1 Ambitious Dream Station".into()))
        );
        assert_eq!(
            parse_delivery("Deliver 0/6 Decari Pod to Wikelo Emporium"),
            Some(("Decari Pod".into(), 0, 6, false, "Wikelo Emporium".into()))
        );
        assert_eq!(parse_delivery("Go To Patrol Coordinates"), None);
        assert_eq!(cargo_key("dropoff_a789-f5_0"), Some("a789-f5_0".into()));
        assert_eq!(cargo_key("d_2607978051_a789-f5_-1_0"), Some("a789-f5_0".into()));
    }

    #[test]
    fn merges_contracts_into_stops() {
        let mut h = HaulingTracker::default();
        h.log(&pick("Port Tressler", "d_1_aaa_-1_0"));
        h.log(&pick("Port Tressler", "d_1_bbb_-1_0"));
        h.log(&LogEvent::ContractAccepted { mission: "m1".into(), title: "Haul A".into() });
        h.log(&obj("m1", "dropoff_aaa_0", "Deliver 0/16 SCU of Iron to Everus Harbor"));
        h.log(&LogEvent::ContractAccepted { mission: "m2".into(), title: "Haul B".into() });
        h.log(&obj("m2", "dropoff_bbb_0", "Deliver 0/8 SCU of Ice to Everus Harbor"));
        h.log(&obj("m2", "dropoff_ccc_0", "Deliver 0/4 SCU of Tin to Seraphim Station"));
        assert!(h.mark_run_start(1_000));
        assert!(!h.mark_run_start(2_000));

        let view = h.view(&[]).unwrap();
        assert_eq!(view.contracts.len(), 2);
        assert_eq!(view.contracts[0].letter, 'A');
        assert_eq!(view.contracts[1].scu, 12);
        let places: Vec<_> = view.stops.iter().map(|s| s.place.as_str()).collect();
        // Tin has no known pick-up (already aboard), so Seraphim can go before Everus, which
        // waits for its cargo from Port Tressler.
        assert_eq!(places, ["Port Tressler", "Seraphim Station", "Everus Harbor"]);
        assert_eq!(view.stops[0].actions.len(), 2);
        assert_eq!(view.next.as_deref(), Some("Port Tressler"));

        // At Port Tressler: the pick-ups tick, Everus Harbor is next.
        h.location(&["Stanton".into(), "microTech".into(), "Port Tressler".into()]);
        let view = h.view(&["Stanton".into(), "microTech".into(), "Port Tressler".into()]).unwrap();
        assert!(view.stops.iter().find(|s| s.place == "Port Tressler").unwrap().done);
        assert!(matches!(view.next.as_deref(), Some("Everus Harbor" | "Seraphim Station")));

        // Partly delivered, then complete.
        h.log(&obj("m1", "dropoff_aaa_0", "Deliver 8/16 SCU of Iron to Everus Harbor"));
        let view = h.view(&[]).unwrap();
        let iron = view.stops.iter().flat_map(|s| &s.actions).find(|a| a.commodity == "Iron" && !a.pickup).unwrap();
        assert_eq!(iron.amount, 8);
        h.log(&LogEvent::ObjectiveCompleted {
            mission: "m1".into(),
            objective: "dropoff_aaa_0".into(),
            text: "Deliver 16/16 SCU of Iron to Everus Harbor".into(),
        });
        h.log(&LogEvent::ContractCompleted { mission: "m1".into(), title: "Haul A".into() });
        let view = h.view(&[]).unwrap();
        assert_eq!(view.contracts.len(), 1);
        h.log(&LogEvent::MissionEnded { mission: "m2".into(), outcome: "Abandon".into() });
        assert!(h.view(&[]).is_none());
        assert_eq!(h.run_started_ms(), None);
    }

    #[test]
    fn route_by_distance_with_the_star_map() {
        let map = crate::starmap::sample();
        let mut h = HaulingTracker::default();
        h.log(&pick("Port Tressler", "d_1_aaa_-1_0"));
        h.log(&LogEvent::ContractAccepted { mission: "m1".into(), title: "Haul A".into() });
        h.log(&obj("m1", "dropoff_aaa_0", "Deliver 0/16 SCU of Iron to Everus Harbor"));
        h.log(&obj("m1", "dropoff_ccc_0", "Deliver 0/4 SCU of Tin to Seraphim Station"));
        h.log(&obj("m1", "dropoff_ddd_0", "Deliver 0/4 SCU of Gold to Everus Harbor"));
        let surface: Vec<String> = ["Stanton", "microTech", "Shubin Mining Facility SM0-10"].map(String::from).to_vec();
        // Everus Harbor has the most work but waits for Port Tressler's cargo; Seraphim is nearer.
        let view = h.view_with_map(&surface, Some(&map)).unwrap();
        let places: Vec<_> = view.stops.iter().map(|s| s.place.as_str()).collect();
        assert_eq!(places, ["Port Tressler", "Seraphim Station", "Everus Harbor"]);
        // Without the map, a stop with more open work comes first among equals.
        let tressler: Vec<String> = ["Stanton", "microTech", "Port Tressler"].map(String::from).to_vec();
        h.location(&tressler);
        assert_eq!(h.view(&tressler).unwrap().next.as_deref(), Some("Everus Harbor"));
        let view = h.view_with_map(&tressler, Some(&map)).unwrap();
        assert_eq!(view.next.as_deref(), Some("Seraphim Station"));
        assert!(view.stops.last().unwrap().done, "finished stops stay last");
    }

    #[test]
    fn place_names_match_loosely() {
        assert!(same_place("Port Tressler", "port-tressler"));
        assert!(same_place("Everus Harbor", "Everus Harbor (Hurston)"));
        assert!(!same_place("Everus Harbor", "Port Tressler"));
        assert!(!same_place("", "Port Tressler"));
    }
}
