//! Event toasts: short pop-ups for things that just happened (died, downed, respawned, armistice
//! in/out, jurisdiction, CrimeStat, aUEC changes). Worked out by comparing each frame with the
//! one before; the first frame of a session only sets the baseline.

use sc_telemetry_proto::v1::{game_event::GameEventType, TelemetryStreamResponse};

pub use crate::alerts::Level;
use serde::Serialize;

/// How long a toast stays, in ms of game time.
pub const TOAST_MS: i64 = 6_000;
/// At most this many toasts at once.
const MAX_TOASTS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToastKind {
    Died,
    Downed,
    Respawned,
    ArmisticeEntered,
    ArmisticeLeft,
    Jurisdiction,
    CrimeStat,
    Money,
    QuantumArrival,
    NextStop,
    /// How the player died, from the game log.
    DeathCause,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub level: Level,
    pub text: String,
    /// Money toasts: the change in aUEC (so streamer mode can hide it).
    pub amount: Option<i64>,
    /// The text without other players' names, for streamer mode.
    #[serde(skip)]
    pub safe_text: Option<String>,
    #[serde(skip)]
    pub until_ms: i64,
}

#[derive(Debug, Default)]
pub struct EventTracker {
    baseline: bool,
    armistice: Option<bool>,
    jurisdiction: Option<String>,
    crime_stat: u32,
    uec: i64,
    toasts: Vec<Toast>,
    next_id: u64,
    /// Toasts raised since the last [`EventTracker::take_fresh`], for the session log.
    fresh: Vec<Toast>,
}

impl EventTracker {
    /// Forgets the baseline (new session): the next frame raises no toasts.
    pub fn reset_baseline(&mut self) {
        self.baseline = false;
    }

    pub fn update(&mut self, frame: &TelemetryStreamResponse, now_ms: i64) {
        self.toasts.retain(|t| t.until_ms > now_ms);

        if let Some(events) = &frame.events {
            for event in &events.events {
                match event.r#type() {
                    // The game can send the same death twice in a row: one toast (and one death) each.
                    GameEventType::ActorDead if !self.showing(ToastKind::Died) => {
                        self.push(now_ms, ToastKind::Died, Level::Danger, "You died".into(), None);
                    }
                    GameEventType::ActorDowned if !self.showing(ToastKind::Downed) => {
                        self.push(now_ms, ToastKind::Downed, Level::Danger, "Downed".into(), None);
                    }
                    GameEventType::ActorRespawn => {
                        self.push(now_ms, ToastKind::Respawned, Level::Info, "Respawned".into(), None);
                    }
                    _ => {}
                }
            }
        }

        let Some(state) = frame.actor.as_ref().and_then(|a| a.state.as_ref()) else {
            return;
        };
        let location = state.location.as_ref();
        let armistice = location.map(|l| l.armistice_zone);
        let jurisdiction = location
            .and_then(|l| l.jurisdiction.as_ref())
            .map(|j| {
                if j.display_name.is_empty() {
                    j.id.clone()
                } else {
                    j.display_name.clone()
                }
            })
            .filter(|name| !name.is_empty());

        if self.baseline {
            if let (Some(before), Some(now)) = (self.armistice, armistice) {
                if before != now {
                    if now {
                        self.push(now_ms, ToastKind::ArmisticeEntered, Level::Good, "Entered armistice zone".into(), None);
                    } else {
                        self.push(now_ms, ToastKind::ArmisticeLeft, Level::Caution, "Left armistice zone".into(), None);
                    }
                }
            }
            if jurisdiction.is_some() && jurisdiction != self.jurisdiction {
                let name = jurisdiction.clone().unwrap_or_default();
                self.push(now_ms, ToastKind::Jurisdiction, Level::Info, format!("Entered {name} jurisdiction"), None);
            }
            if state.crime_stat != self.crime_stat {
                let (level, text) = if state.crime_stat > self.crime_stat {
                    (Level::Danger, format!("CrimeStat {}", state.crime_stat))
                } else if state.crime_stat == 0 {
                    (Level::Good, "CrimeStat cleared".to_owned())
                } else {
                    (Level::Good, format!("CrimeStat down to {}", state.crime_stat))
                };
                self.push(now_ms, ToastKind::CrimeStat, level, text, None);
            }
            let delta = state.uec_balance - self.uec;
            if delta != 0 {
                let (level, sign) = if delta > 0 { (Level::Good, "+") } else { (Level::Info, "-") };
                let text = format!("{sign}{} aUEC", group_thousands(delta.unsigned_abs()));
                self.push(now_ms, ToastKind::Money, level, text, Some(delta));
            }
        }

        self.baseline = true;
        if armistice.is_some() {
            self.armistice = armistice;
        }
        if jurisdiction.is_some() {
            self.jurisdiction = jurisdiction;
        }
        self.crime_stat = state.crime_stat;
        self.uec = state.uec_balance;
    }

    /// How the player died: stays twice as long, and keeps a name-free text for streamer mode.
    pub fn notify_death(&mut self, now_ms: i64, text: String, safe_text: String) {
        self.push(now_ms, ToastKind::DeathCause, Level::Danger, text, None);
        if let Some(t) = self.toasts.last_mut() {
            t.safe_text = Some(safe_text.clone());
            t.until_ms = now_ms + 2 * TOAST_MS;
        }
        if let Some(t) = self.fresh.last_mut() {
            t.safe_text = Some(safe_text);
        }
    }

    /// Adds a toast from outside the frame diff (for example a quantum arrival).
    pub fn notify(&mut self, now_ms: i64, kind: ToastKind, level: Level, text: String) {
        self.push(now_ms, kind, level, text, None);
    }

    fn push(&mut self, now_ms: i64, kind: ToastKind, level: Level, text: String, amount: Option<i64>) {
        self.next_id += 1;
        let toast = Toast {
            id: self.next_id,
            kind,
            level,
            text,
            amount,
            safe_text: None,
            until_ms: now_ms + TOAST_MS,
        };
        self.fresh.push(toast.clone());
        self.toasts.push(toast);
        if self.toasts.len() > MAX_TOASTS {
            self.toasts.remove(0);
        }
    }

    fn showing(&self, kind: ToastKind) -> bool {
        self.toasts.iter().any(|t| t.kind == kind)
    }

    /// Toasts raised since the last call.
    pub fn take_fresh(&mut self) -> Vec<Toast> {
        std::mem::take(&mut self.fresh)
    }

    /// Toasts still showing, oldest first.
    #[must_use]
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }
}

/// `12345678` → `"12,345,678"`.
#[must_use]
pub fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{ActorFrame, ActorLocation, ActorState, EventsFrame, GameEvent, LocationName};

    fn frame(armistice: bool, jurisdiction: &str, crime: u32, uec: i64, events: &[GameEventType]) -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            actor: Some(ActorFrame {
                state: Some(ActorState {
                    crime_stat: crime,
                    uec_balance: uec,
                    location: Some(ActorLocation {
                        hierarchy: vec![],
                        jurisdiction: (!jurisdiction.is_empty()).then(|| LocationName {
                            id: jurisdiction.to_lowercase(),
                            display_name: jurisdiction.to_owned(),
                        }),
                        armistice_zone: armistice,
                    }),
                    ..ActorState::default()
                }),
                ..ActorFrame::default()
            }),
            events: (!events.is_empty()).then(|| EventsFrame {
                events: events.iter().map(|e| GameEvent { r#type: *e as i32 }).collect(),
            }),
            ..TelemetryStreamResponse::default()
        }
    }

    fn kinds(t: &EventTracker) -> Vec<ToastKind> {
        t.toasts().iter().map(|t| t.kind).collect()
    }

    #[test]
    fn the_first_frame_only_sets_the_baseline() {
        let mut t = EventTracker::default();
        t.update(&frame(true, "Hurston Dynamics", 2, 50_000, &[]), 0);
        assert!(t.toasts().is_empty());
    }

    #[test]
    fn changes_raise_toasts() {
        let mut t = EventTracker::default();
        t.update(&frame(true, "Hurston Dynamics", 0, 50_000, &[]), 0);
        t.update(&frame(false, "Hurston Dynamics", 0, 52_400, &[]), 100);
        assert_eq!(kinds(&t), vec![ToastKind::ArmisticeLeft, ToastKind::Money]);
        assert_eq!(t.toasts()[1].text, "+2,400 aUEC");
        assert_eq!(t.toasts()[1].amount, Some(2_400));
        t.update(&frame(false, "microTech", 1, 51_000, &[]), 200);
        let texts: Vec<_> = t.toasts().iter().map(|t| t.text.as_str()).collect();
        assert!(texts.contains(&"Entered microTech jurisdiction"));
        assert!(texts.contains(&"CrimeStat 1"));
        assert!(texts.contains(&"-1,400 aUEC"));
    }

    #[test]
    fn game_events_raise_toasts_and_toasts_expire() {
        let mut t = EventTracker::default();
        t.update(&frame(true, "", 0, 0, &[GameEventType::ActorDowned, GameEventType::ActorDead]), 0);
        assert_eq!(kinds(&t), vec![ToastKind::Downed, ToastKind::Died]);
        t.update(&frame(true, "", 0, 0, &[GameEventType::ActorDead]), 500);
        assert_eq!(kinds(&t), vec![ToastKind::Downed, ToastKind::Died], "a repeated death counts once");
        t.update(&frame(true, "", 0, 0, &[GameEventType::ActorRespawn]), 1_000);
        assert_eq!(t.toasts().len(), 3);
        t.update(&frame(true, "", 0, 0, &[]), TOAST_MS + 1);
        assert_eq!(kinds(&t), vec![ToastKind::Respawned]);
    }

    #[test]
    fn a_missing_jurisdiction_is_no_change() {
        let mut t = EventTracker::default();
        t.update(&frame(true, "Stanton", 0, 0, &[]), 0);
        t.update(&frame(true, "", 0, 0, &[]), 100);
        t.update(&frame(true, "Stanton", 0, 0, &[]), 200);
        assert!(t.toasts().is_empty());
    }

    #[test]
    fn thousands_are_grouped() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1,000");
        assert_eq!(group_thousands(12_345_678), "12,345,678");
    }
}
