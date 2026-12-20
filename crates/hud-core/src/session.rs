//! One play session: earnings by kind, deaths, jumps, contracts and time per activity.
//!
//! Money comes from the telemetry wallet balance. Each change is put in a category by what
//! the game log said around the same time: a completed contract, a terminal transaction, and
//! so on. A change the log doesn't explain is upkeep when it is spent and "other" when earned.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::context::Context;
use crate::events::{Toast, ToastKind};
use crate::gamelog::LogEvent;

/// How long a balance change waits for a matching log line, either side.
const MATCH_MS: i64 = 20_000;
/// A gap between frames longer than this isn't counted as play time.
const MAX_GAP_MS: i64 = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Earning {
    Contracts,
    Trading,
    Refinery,
    Upkeep,
    Other,
}

/// What the recap shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recap {
    pub started_ms: i64,
    pub ended_ms: i64,
    /// Milliseconds of play, gaps and menus left out.
    pub played_ms: i64,
    pub balance_start: Option<i64>,
    pub balance_end: Option<i64>,
    /// Net aUEC per category.
    pub earnings: BTreeMap<Earning, i64>,
    pub deaths: u32,
    pub downs: u32,
    pub jumps: u32,
    pub contracts_completed: u32,
    pub contracts_failed: u32,
    pub contracts_abandoned: u32,
    /// Milliseconds per activity: "On foot", "Piloting", …
    pub activity: BTreeMap<String, i64>,
}

impl Recap {
    /// The net change across all categories.
    #[must_use]
    pub fn net(&self) -> i64 {
        self.earnings.values().sum()
    }
}

#[derive(Debug, Default)]
pub struct SessionTracker {
    recap: Recap,
    active: bool,
    last_ms: Option<i64>,
    last_activity: Option<&'static str>,
    /// Balance changes waiting for a log line: (time, change).
    pending: Vec<(i64, i64)>,
    /// Log lines that explain a balance change: (time, category).
    marks: Vec<(i64, Earning)>,
}

/// The activity a context counts as, or `None` when it isn't play time.
#[must_use]
pub fn activity(context: Context, ops: bool) -> Option<&'static str> {
    Some(match context {
        Context::OnFoot | Context::Eva => "On foot",
        Context::Pilot if ops => "Mining and salvage",
        Context::Pilot => "Piloting",
        Context::Crew | Context::Seated if ops => "Mining and salvage",
        Context::Crew | Context::Seated => "Crew",
        Context::Turret => "Turret",
        Context::Offline | Context::Menu | Context::Loading | Context::Paused => return None,
    })
}

impl SessionTracker {
    /// Whether anything has been recorded since the last [`SessionTracker::finish`].
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
    }

    /// One telemetry frame: the time, what the player is doing and the wallet.
    pub fn frame(&mut self, now_ms: i64, activity: Option<&'static str>, balance: Option<i64>) {
        if !self.active {
            self.active = true;
            self.recap = Recap { started_ms: now_ms, ..Recap::default() };
        }
        if let (Some(last), Some(name)) = (self.last_ms, self.last_activity) {
            let gap = now_ms - last;
            if (0..=MAX_GAP_MS).contains(&gap) {
                *self.recap.activity.entry(name.to_owned()).or_default() += gap;
                self.recap.played_ms += gap;
            }
        }
        self.last_ms = Some(now_ms);
        self.last_activity = activity;
        self.recap.ended_ms = self.recap.ended_ms.max(now_ms);
        if let Some(balance) = balance {
            self.recap.balance_start.get_or_insert(balance);
            self.recap.balance_end = Some(balance);
        }
        self.settle(now_ms, false);
    }

    /// Toasts from the event tracker: money, deaths, arrivals.
    pub fn toasts(&mut self, toasts: &[Toast], now_ms: i64) {
        for toast in toasts {
            match toast.kind {
                ToastKind::Money => {
                    if let Some(amount) = toast.amount {
                        self.pending.push((now_ms, amount));
                    }
                }
                ToastKind::Died => self.recap.deaths += 1,
                ToastKind::Downed => self.recap.downs += 1,
                ToastKind::QuantumArrival => self.recap.jumps += 1,
                _ => {}
            }
        }
    }

    /// A game-log event.
    pub fn log(&mut self, time_ms: i64, event: &LogEvent) {
        if !self.active {
            return;
        }
        match event {
            LogEvent::ContractCompleted { .. } => {
                self.recap.contracts_completed += 1;
                self.marks.push((time_ms, Earning::Contracts));
            }
            LogEvent::Awarded { .. } => self.marks.push((time_ms, Earning::Contracts)),
            LogEvent::ContractFailed { .. } => self.recap.contracts_failed += 1,
            LogEvent::MissionEnded { outcome, .. } if outcome == "Abandon" => {
                self.recap.contracts_abandoned += 1;
            }
            LogEvent::Transaction => self.marks.push((time_ms, Earning::Trading)),
            _ => {}
        }
    }

    /// A refinery job was collected or paid for (from the refinery timer).
    pub fn refinery(&mut self, time_ms: i64) {
        self.marks.push((time_ms, Earning::Refinery));
    }

    /// Sorts balance changes older than the match window into categories. `all` settles the
    /// rest too (end of session).
    fn settle(&mut self, now_ms: i64, all: bool) {
        let marks = &self.marks;
        let earnings = &mut self.recap.earnings;
        self.pending.retain(|&(at, amount)| {
            if !all && now_ms - at < MATCH_MS {
                return true;
            }
            let near = marks
                .iter()
                .filter(|(t, _)| (t - at).abs() <= MATCH_MS)
                .min_by_key(|(t, kind)| ((t - at).abs(), *kind == Earning::Contracts && amount < 0))
                .map(|&(_, kind)| kind);
            let kind = match near {
                Some(Earning::Contracts) if amount < 0 => Earning::Upkeep,
                Some(kind) => kind,
                None if amount < 0 => Earning::Upkeep,
                None => Earning::Other,
            };
            *earnings.entry(kind).or_default() += amount;
            false
        });
        self.marks.retain(|(t, _)| now_ms - t <= MATCH_MS * 2);
    }

    /// The recap so far, without ending the session.
    #[must_use]
    pub fn peek(&self) -> Recap {
        let mut copy = SessionTracker {
            recap: self.recap.clone(),
            pending: self.pending.clone(),
            marks: self.marks.clone(),
            ..SessionTracker::default()
        };
        copy.settle(i64::MAX, true);
        copy.recap
    }

    /// Ends the session and gives its recap, or `None` when nothing was played.
    pub fn finish(&mut self) -> Option<Recap> {
        if !self.active {
            return None;
        }
        self.settle(i64::MAX, true);
        let recap = std::mem::take(&mut self.recap);
        *self = Self::default();
        Some(recap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::Level;

    fn money(amount: i64) -> Toast {
        Toast { id: 0, kind: ToastKind::Money, level: Level::Info, text: String::new(), amount: Some(amount), safe_text: None, until_ms: 0 }
    }

    fn kind(kind: ToastKind) -> Toast {
        Toast { id: 0, kind, level: Level::Info, text: String::new(), amount: None, safe_text: None, until_ms: 0 }
    }

    #[test]
    fn earnings_follow_the_log() {
        let mut s = SessionTracker::default();
        s.frame(0, Some("Piloting"), Some(10_000));
        // Contract paid: the log line comes a little after the balance change.
        s.toasts(&[money(25_000)], 1_000);
        s.log(3_000, &LogEvent::ContractCompleted { mission: "m".into(), title: "t".into() });
        // Bought cargo at a terminal, sold it later.
        s.log(60_000, &LogEvent::Transaction);
        s.toasts(&[money(-8_000)], 60_500);
        s.log(120_000, &LogEvent::Transaction);
        s.toasts(&[money(12_000)], 120_200);
        // Refuel: nothing in the log.
        s.toasts(&[money(-1_500)], 200_000);
        // Something else paid out.
        s.toasts(&[money(700)], 300_000);
        s.toasts(&[kind(ToastKind::Died), kind(ToastKind::QuantumArrival), kind(ToastKind::QuantumArrival)], 301_000);
        s.frame(302_000, Some("Piloting"), Some(37_700));
        let recap = s.finish().unwrap();
        assert_eq!(recap.earnings.get(&Earning::Contracts), Some(&25_000));
        assert_eq!(recap.earnings.get(&Earning::Trading), Some(&4_000));
        assert_eq!(recap.earnings.get(&Earning::Upkeep), Some(&-1_500));
        assert_eq!(recap.earnings.get(&Earning::Other), Some(&700));
        assert_eq!(recap.net(), 28_200);
        assert_eq!(recap.contracts_completed, 1);
        assert_eq!((recap.deaths, recap.jumps), (1, 2));
        assert_eq!(recap.balance_start, Some(10_000));
        assert_eq!(recap.balance_end, Some(37_700));
        assert!(!s.active());
    }

    #[test]
    fn activity_time_skips_gaps_and_menus() {
        let mut s = SessionTracker::default();
        for i in 0..=10 {
            s.frame(i * 1_000, Some("On foot"), None);
        }
        for i in 11..=20 {
            s.frame(i * 1_000, Some("Piloting"), None);
        }
        s.frame(21_000, None, None);
        s.frame(25_000, Some("Piloting"), None);
        // A long gap (game minimised, connection lost) counts for nothing.
        s.frame(90_000, Some("Piloting"), None);
        let recap = s.finish().unwrap();
        assert_eq!(recap.activity.get("On foot"), Some(&11_000));
        assert_eq!(recap.activity.get("Piloting"), Some(&10_000));
        assert_eq!(recap.played_ms, 21_000);
    }

    #[test]
    fn peek_does_not_end_the_session() {
        let mut s = SessionTracker::default();
        s.frame(0, Some("On foot"), Some(1));
        s.toasts(&[money(-5)], 0);
        assert_eq!(s.peek().earnings.get(&Earning::Upkeep), Some(&-5));
        assert!(s.active());
        assert_eq!(SessionTracker::default().finish(), None);
    }
}
