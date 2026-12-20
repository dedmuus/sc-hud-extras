//! Reads the game's `Game.log`: contracts, objectives, hauling stops and a few notifications.
//!
//! The log is only read, never written. Line formats come from the game's own logs and can
//! change with any patch, so everything here is best effort: an unknown line is ignored.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Something the log said happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LogEvent {
    ContractAccepted { mission: String, title: String },
    ContractCompleted { mission: String, title: String },
    ContractFailed { mission: String, title: String },
    /// The mission ended for the player: `Complete`, `Fail` or `Abandon`.
    MissionEnded { mission: String, outcome: String },
    NewObjective { mission: String, objective: String, text: String },
    ObjectiveCompleted { mission: String, objective: String, text: String },
    /// A cargo pick-up or drop-off for a hauling contract.
    HaulingStop {
        pickup: bool,
        /// The place name the game shows, for example "Port Tressler".
        place: String,
        /// The game's internal location code, for example `RestStop_Stanton_4_PortTressler`.
        code: String,
        objective: String,
        source: String,
    },
    QuantumArrived,
    Incapacitated,
    /// A shop or commodity terminal finished a purchase or sale.
    Transaction,
    Awarded { amount: i64 },
    CrimeCommitted,
    /// Who is playing: the handle and the player id the other death lines use.
    LocalPlayer { name: String, id: String },
    /// A ship was damaged to a new level (2 = fully destroyed).
    VehicleDestroyed {
        class: String,
        owner: String,
        reason: String,
        /// `none` when the game names no one.
        killer: String,
        level: u32,
    },
    /// The game's own death line (older builds; recent ones may not write it).
    ActorDeath {
        victim: String,
        victim_id: String,
        killer: String,
        killer_id: String,
        weapon: String,
        damage: String,
    },
}

/// One parsed line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// Unix ms, from the line's UTC timestamp.
    pub time_ms: i64,
    pub event: LogEvent,
}

/// Parses one log line. `None` for every line that isn't one of [`LogEvent`].
#[must_use]
pub fn parse(line: &str) -> Option<LogLine> {
    let time_ms = timestamp(line)?;
    let event = if let Some(text) = between(line, "Added notification \"", "\" [") {
        notification(text, line)?
    } else if line.contains("<EndMission>") {
        LogEvent::MissionEnded {
            mission: between(line, "MissionId[", "]")?.to_owned(),
            outcome: between(line, "CompletionType[", "]")?.to_owned(),
        }
    } else if line.contains("<CreateHaulingObjectiveHandler>") {
        hauling(line)?
    } else if line.contains("<Quantum Drive Arrived - Arrived at Final Destination>") {
        LogEvent::QuantumArrived
    } else if line.contains("<Expect Incoming Connection>") {
        LogEvent::LocalPlayer {
            name: between(line, "nickname=\"", "\"")?.to_owned(),
            id: between(line, "playerGEID=", " ")?.to_owned(),
        }
    } else if line.contains("<Vehicle Destroyed>") {
        let class = between(line, "class '", "'")?.to_owned();
        let level = between(line, "-> [", "]")?.parse().ok()?;
        LogEvent::VehicleDestroyed {
            class,
            owner: between(line, "owner player [", "]")?.to_owned(),
            reason: between(line, "reason [", "]")?.to_owned(),
            killer: between(line, "killer '", "'")?.to_owned(),
            level,
        }
    } else if line.contains("<Actor Death>") {
        let (_, after) = line.split_once("CActor::Kill: '")?;
        LogEvent::ActorDeath {
            victim: after.split('\'').next()?.to_owned(),
            victim_id: between(after, "[", "]")?.to_owned(),
            killer: between(after, "killed by '", "'")?.to_owned(),
            killer_id: between(after.split_once("killed by '")?.1, "[", "]")?.to_owned(),
            weapon: between(after, "using '", "'")?.to_owned(),
            damage: between(after, "damage type '", "'")?.to_owned(),
        }
    } else {
        return None;
    };
    Some(LogLine { time_ms, event })
}

fn notification(text: &str, line: &str) -> Option<LogEvent> {
    let (head, rest) = text.split_once(':').unwrap_or((text, ""));
    let title = clean(rest);
    let mission = between(line, "MissionId: [", "]").unwrap_or_default().to_owned();
    Some(match head.trim() {
        "Contract Accepted" => LogEvent::ContractAccepted { mission, title },
        "Contract Complete" | "Contract Completed" => LogEvent::ContractCompleted { mission, title },
        "Contract Failed" => LogEvent::ContractFailed { mission, title },
        "New Objective" => LogEvent::NewObjective {
            mission,
            objective: between(line, "ObjectiveId: [", "]").unwrap_or_default().to_owned(),
            text: title,
        },
        "Objective Complete" => LogEvent::ObjectiveCompleted {
            mission,
            objective: between(line, "ObjectiveId: [", "]").unwrap_or_default().to_owned(),
            text: title,
        },
        "Incapacitated" => LogEvent::Incapacitated,
        "Transaction Complete" => LogEvent::Transaction,
        "Crime Committed" | "CrimeStat Rating Increased" => LogEvent::CrimeCommitted,
        other => {
            // "Awarded 500 aUEC"
            let amount = other.strip_prefix("Awarded ")?.strip_suffix(" aUEC")?;
            LogEvent::Awarded { amount: amount.replace(',', "").parse().ok()? }
        }
    })
}

fn hauling(line: &str) -> Option<LogEvent> {
    let pickup = line.contains("> Pick created");
    if !pickup && !line.contains("> Dropoff created") {
        return None;
    }
    let location = between(line, "locationName: ", ", locationHash")?;
    if location.starts_with("UNKNOWN") {
        return None;
    }
    // "Port Tressler [RestStop_Stanton_4_PortTressler]"
    let (place, code) = match location.rsplit_once(" [") {
        Some((place, code)) => (place.trim(), code.trim_end_matches(']')),
        None => (location, ""),
    };
    Some(LogEvent::HaulingStop {
        pickup,
        place: place.to_owned(),
        code: code.to_owned(),
        objective: between(line, "objectiveId: ", ",").unwrap_or_default().to_owned(),
        source: between(line, "sourcename: ", ",").unwrap_or_default().to_owned(),
    })
}

/// Drops the game's markup (`<EM4>[100 Rep]</EM4>`) and trailing colons.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let tag_end = rest[start..].find('>').map_or(rest.len(), |i| start + i + 1);
        let tag = &rest[start..tag_end];
        rest = &rest[tag_end..];
        // Skip everything up to the closing tag, e.g. the reputation in <EM4>…</EM4>.
        if !tag.starts_with("</") {
            let name = tag.trim_start_matches('<').trim_end_matches('>');
            if let Some(close) = rest.find(&format!("</{name}>")) {
                rest = &rest[close + name.len() + 3..];
            }
        }
    }
    out.push_str(rest);
    out.trim().trim_end_matches(':').trim().to_owned()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from = text.find(start)? + start.len();
    let len = text[from..].find(end)?;
    Some(&text[from..from + len])
}

/// `<2026-12-19T23:53:30.744Z>` at the start of a line, as Unix ms.
#[must_use]
pub fn timestamp(line: &str) -> Option<i64> {
    let stamp = line.strip_prefix('<')?.get(..24)?;
    if !stamp.ends_with('Z') {
        return None;
    }
    let num = |range: std::ops::Range<usize>| stamp.get(range)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s, ms) = (num(11..13)?, num(14..16)?, num(17..19)?, num(20..23)?);
    Some(days_from_civil(y, mo, d) * 86_400_000 + ((h * 60 + mi) * 60 + s) * 1000 + ms)
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Follows a growing log file. Opens it read-only each time, so the game is never blocked.
#[derive(Debug)]
pub struct LogTail {
    path: PathBuf,
    offset: u64,
    /// The first bytes of the file, to notice the game starting a new log.
    head: Vec<u8>,
    partial: Vec<u8>,
}

/// At most this much is read per call, so a huge backlog is spread over several calls.
const READ_LIMIT: u64 = 4 << 20;

impl LogTail {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path, offset: 0, head: Vec::new(), partial: Vec::new() }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The new complete lines since the last call. `restarted` is true when the game began a
    /// new log (a new game session); the lines then come from the new file's start.
    pub fn poll(&mut self) -> std::io::Result<(Vec<String>, bool)> {
        let mut file = File::open(&self.path)?;
        let len = file.metadata()?.len();
        let mut head = vec![0; 64.min(len as usize)];
        file.read_exact(&mut head)?;
        let restarted = len < self.offset || (!self.head.is_empty() && !head.starts_with(&self.head[..self.head.len().min(head.len())]));
        if restarted {
            self.offset = 0;
            self.partial.clear();
        }
        if head.len() >= self.head.len() {
            self.head = head;
        }
        if len == self.offset {
            return Ok((Vec::new(), restarted));
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut buf = Vec::new();
        file.take(READ_LIMIT).read_to_end(&mut buf)?;
        self.offset += buf.len() as u64;
        self.partial.extend_from_slice(&buf);
        let mut lines = Vec::new();
        if let Some(end) = self.partial.iter().rposition(|&b| b == b'\n') {
            let complete: Vec<u8> = self.partial.drain(..=end).collect();
            lines.extend(
                String::from_utf8_lossy(&complete)
                    .lines()
                    .map(|l| l.trim_end_matches('\r').to_owned())
                    .filter(|l| !l.is_empty()),
            );
        }
        Ok((lines, restarted))
    }
}

/// `Game.log` in a channel folder (for example `...\StarCitizen\LIVE`).
#[must_use]
pub fn log_path(channel_root: &Path) -> PathBuf {
    channel_root.join("Game.log")
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIL: &str = "00000000-0000-0000-0000-000000000000";

    fn note(text: &str, mission: &str, objective: &str) -> String {
        format!(
            "<2026-12-19T23:53:30.744Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{text}\" [21] to queue. New queue size: 1, MissionId: [{mission}], ObjectiveId: [{objective}] [Team_CoreGameplayFeatures][Missions][Comms]"
        )
    }

    #[test]
    fn timestamps_are_utc_ms() {
        assert_eq!(timestamp("<1970-01-01T00:00:01.500Z> x"), Some(1500));
        assert_eq!(timestamp("<2026-12-19T23:53:30.744Z> [Notice]"), Some(1_797_724_410_744));
        assert_eq!(timestamp("   \"Contract Accepted\" [21]"), None);
    }

    #[test]
    fn contract_notifications() {
        let line = note("Contract Accepted:  Recover Lost Cargo <EM4>[100/400 Rep] [BP]*</EM4>: ", "cab1", "");
        assert_eq!(
            parse(&line).unwrap().event,
            LogEvent::ContractAccepted { mission: "cab1".into(), title: "Recover Lost Cargo".into() }
        );
        let line = note("Contract Complete: Claim #69425: Aegis Gladius Salvage Rights: ", "a5", "");
        assert_eq!(
            parse(&line).unwrap().event,
            LogEvent::ContractCompleted { mission: "a5".into(), title: "Claim #69425: Aegis Gladius Salvage Rights".into() }
        );
        let line = note("New Objective: Deliver Medical Supplies To Covalex Main Site I2EE57: ", "cab1", "dropoff_1_0");
        assert_eq!(
            parse(&line).unwrap().event,
            LogEvent::NewObjective {
                mission: "cab1".into(),
                objective: "dropoff_1_0".into(),
                text: "Deliver Medical Supplies To Covalex Main Site I2EE57".into()
            }
        );
        assert_eq!(parse(&note("Transaction Complete: ", NIL, "")).unwrap().event, LogEvent::Transaction);
        assert_eq!(parse(&note("Awarded 1,500 aUEC: ", NIL, "")).unwrap().event, LogEvent::Awarded { amount: 1500 });
        assert_eq!(parse(&note("Hunger & Thirst: Eat and drink regularly.", NIL, "")), None);
        assert_eq!(parse(&note("Entered Monitored Space: ", NIL, "")), None);
    }

    #[test]
    fn mission_end_and_hauling() {
        let line = "<2026-12-20T00:12:40.292Z> [Notice] <EndMission> Ending mission for player. MissionId[cab1] Player[someone] PlayerId[1] CompletionType[Abandon] Reason[Player left] [Team_MissionFeatures][Missions]";
        assert_eq!(
            parse(line).unwrap().event,
            LogEvent::MissionEnded { mission: "cab1".into(), outcome: "Abandon".into() }
        );
        let line = "<2025-07-27T08:14:05.529Z> [Notice] <CreateHaulingObjectiveHandler> Dropoff created - [Cient] sourcename: HaulCargo_AtoB_GoblinG_Medium, missionId: 00000000-0000-0000-0000-000000000000, locationName: Orison [LandingZone_Stanton_2_Orison], locationHash: 2107825500, locationSuperGUID: x, objectiveId: d_2107825500_a789_0_0, objectiveTokenDebugName: Hauling [Team_MissionFeatures][Missions]";
        assert_eq!(
            parse(line).unwrap().event,
            LogEvent::HaulingStop {
                pickup: false,
                place: "Orison".into(),
                code: "LandingZone_Stanton_2_Orison".into(),
                objective: "d_2107825500_a789_0_0".into(),
                source: "HaulCargo_AtoB_GoblinG_Medium".into(),
            }
        );
        let unknown = line.replace("Orison [LandingZone_Stanton_2_Orison]", "UNKNOWN LOCATION NAME");
        assert_eq!(parse(&unknown), None);
    }

    #[test]
    fn tail_follows_growth_and_restarts() {
        let dir = std::env::temp_dir().join(format!("hud-core-tail-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Game.log");
        std::fs::write(&path, "<2026-01-01T00:00:00.000Z> one\n<2026-01-01T00:00:01.000Z> tw").unwrap();
        let mut tail = LogTail::new(path.clone());
        let (lines, restarted) = tail.poll().unwrap();
        assert_eq!(lines.len(), 1);
        assert!(!restarted);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("o\r\n");
        std::fs::write(&path, &text).unwrap();
        let (lines, _) = tail.poll().unwrap();
        assert_eq!(lines, vec!["<2026-01-01T00:00:01.000Z> two".to_owned()]);
        std::fs::write(&path, "<2026-02-02T00:00:00.000Z> new session\n").unwrap();
        let (lines, restarted) = tail.poll().unwrap();
        assert!(restarted);
        assert_eq!(lines.len(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }
}
