//! How the player died: joins the game's death event (telemetry) with what `Game.log` says
//! around the same moment (the player's ship destroyed, or the game's own death line with the
//! killer and weapon), and the player's blood oxygen just before.
//!
//! Recent game builds write no killer names, so the cause is often only "your ship was
//! destroyed (collision)" or unknown. Both are still worth a line.

use crate::gamelog::LogEvent;

/// Log causes this long before the death still count (the ship can blow up a moment before).
const BEFORE_MS: i64 = 15_000;
/// Wait this long after the death for the log to catch up before saying "unknown".
const WAIT_MS: i64 = 8_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    pub text: String,
    /// The same without the other player's name, for streamer mode.
    pub safe_text: String,
}

#[derive(Clone, Debug)]
enum Seen {
    Ship { class: String, reason: String, killer: String },
    Killed { killer: String, weapon: String, damage: String },
}

#[derive(Debug, Default)]
pub struct DeathTracker {
    name: Option<String>,
    id: Option<String>,
    ship_class: Option<String>,
    ship_name: Option<String>,
    oxygen: Option<f32>,
    seen: Vec<(i64, Seen)>,
    /// A death waiting for its cause, and the blood oxygen just before it.
    pending: Option<(i64, Option<f32>)>,
}

impl DeathTracker {
    /// The ship the player is in (kept after they leave it) and their blood oxygen.
    pub fn frame(&mut self, ship: Option<(&str, &str)>, oxygen: Option<f32>) {
        if let Some((class, name)) = ship {
            self.ship_class = Some(class.to_owned());
            self.ship_name = Some(name.to_owned());
        }
        if oxygen.is_some() {
            self.oxygen = oxygen;
        }
    }

    pub fn log(&mut self, time_ms: i64, event: &LogEvent) {
        match event {
            LogEvent::LocalPlayer { name, id } => {
                self.name = Some(name.clone());
                self.id = Some(id.clone());
            }
            LogEvent::VehicleDestroyed { class, owner, reason, killer, level } if *level >= 2 => {
                let mine = self.id.as_deref().map_or_else(
                    || self.ship_class.as_deref() == Some(class.as_str()),
                    |id| id == owner,
                );
                if mine {
                    let seen = Seen::Ship { class: class.clone(), reason: reason.clone(), killer: killer.clone() };
                    self.seen.push((time_ms, seen));
                }
            }
            LogEvent::ActorDeath { victim, victim_id, killer, weapon, damage, .. } => {
                let me = self.id.as_deref() == Some(victim_id.as_str()) || self.name.as_deref() == Some(victim.as_str());
                if me {
                    let seen = Seen::Killed { killer: killer.clone(), weapon: weapon.clone(), damage: damage.clone() };
                    self.seen.push((time_ms, seen));
                }
            }
            _ => {}
        }
        self.seen.retain(|(t, _)| time_ms - t < 120_000);
    }

    /// The game said the player died.
    pub fn died(&mut self, now_ms: i64) {
        self.pending = Some((now_ms, self.oxygen));
    }

    /// The cause, once it is known or the wait is over. Each death gives one cause.
    pub fn take_cause(&mut self, now_ms: i64) -> Option<Cause> {
        let (at, oxygen) = self.pending?;
        let near = |t: i64| t >= at - BEFORE_MS && t <= at + WAIT_MS;
        // The game's own death line beats a ship explosion.
        let found = self
            .seen
            .iter()
            .filter(|(t, _)| near(*t))
            .max_by_key(|(_, s)| matches!(s, Seen::Killed { .. }))
            .map(|(_, s)| s.clone());
        let cause = match found {
            Some(seen) => self.describe(&seen),
            None if now_ms - at < WAIT_MS => return None,
            None if oxygen.is_some_and(|o| o <= 5.0) => plain("Suffocated"),
            None => plain("Cause not recorded by the game"),
        };
        self.pending = None;
        Some(cause)
    }

    fn describe(&self, seen: &Seen) -> Cause {
        match seen {
            Seen::Ship { class, reason, killer } => {
                let ship = if self.ship_class.as_deref() == Some(class.as_str()) {
                    self.ship_name.clone().unwrap_or_else(|| tidy(class))
                } else {
                    tidy(class)
                };
                let reason = reason.to_lowercase();
                if named(killer) && self.name.as_deref() != Some(killer.as_str()) {
                    Cause {
                        text: format!("Your {ship} was destroyed by {killer} ({reason})"),
                        safe_text: format!("Your {ship} was destroyed by a player ({reason})"),
                    }
                } else {
                    plain(&format!("Your {ship} was destroyed ({reason})"))
                }
            }
            Seen::Killed { killer, weapon, damage } => {
                let how = [tidy_weapon(weapon), damage.to_lowercase()]
                    .into_iter()
                    .filter(|s| !s.is_empty() && s != "unknown")
                    .collect::<Vec<_>>()
                    .join(", ");
                let how = if how.is_empty() { String::new() } else { format!(" ({how})") };
                if self.name.as_deref() == Some(killer.as_str()) {
                    plain(&format!("Killed yourself{how}"))
                } else if named(killer) {
                    Cause { text: format!("Killed by {killer}{how}"), safe_text: format!("Killed by a player{how}") }
                } else {
                    plain(&format!("Killed{how}"))
                }
            }
        }
    }
}

fn plain(text: &str) -> Cause {
    Cause { text: text.to_owned(), safe_text: text.to_owned() }
}

fn named(killer: &str) -> bool {
    !killer.is_empty() && !killer.eq_ignore_ascii_case("none") && !killer.eq_ignore_ascii_case("unknown")
}

/// `DRAK_Corsair` → `DRAK Corsair`.
fn tidy(class: &str) -> String {
    class.replace('_', " ")
}

/// `behr_sniper_ballistic_01_1234` → `behr sniper ballistic`.
fn tidy_weapon(weapon: &str) -> String {
    weapon
        .split('_')
        .take_while(|p| !p.chars().all(|c| c.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gamelog::parse;

    // Real lines from a game log (ids changed).
    const LOGIN: &str = "<2026-12-20T19:28:29.731Z> [Notice] <Expect Incoming Connection> session=abc node_id=00000000-0000-0000-0000-0000003a9c40 nickname=\"pilot\" playerGEID=111 [Team_Network][Network][Gateway]";
    const SHIP_GONE: &str = "<2026-12-20T21:40:09.431Z> [Notice] <Vehicle Destroyed> Vehicle 'DRAK_Corsair_999' [999] class 'DRAK_Corsair' (owner player [111], driver [0]) destroyed: reason [Collision] level [0] -> [2] flags [4066] killer 'none' [0] authority [0] [Team_CGP4][Vehicle]";
    const OLD_DEATH: &str = "<2025-08-02T03:32:00.939Z> [Notice] <Actor Death> CActor::Kill: 'pilot' [111] in zone 'RSI_Scorpius_1' killed by 'Raider' [222] using 'behr_rifle_ballistic_01_555' [Class behr_rifle_ballistic_01] with damage type 'Bullet' from direction x: 0.000000, y: 0.000000, z: 0.000000 [Team_ActorTech][Actor]";

    fn feed(d: &mut DeathTracker, line: &str) -> i64 {
        let l = parse(line).expect("parses");
        d.log(l.time_ms, &l.event);
        l.time_ms
    }

    #[test]
    fn ship_destroyed_then_died() {
        let mut d = DeathTracker::default();
        feed(&mut d, LOGIN);
        d.frame(Some(("DRAK_Corsair", "Drake Corsair")), Some(100.0));
        let t = feed(&mut d, SHIP_GONE);
        d.died(t + 1_000);
        let c = d.take_cause(t + 1_000).expect("cause");
        assert_eq!(c.text, "Your Drake Corsair was destroyed (collision)");
        assert!(d.take_cause(t + 20_000).is_none(), "one cause per death");
    }

    #[test]
    fn someone_elses_ship_does_not_count() {
        let mut d = DeathTracker::default();
        feed(&mut d, &LOGIN.replace("playerGEID=111", "playerGEID=333"));
        let t = feed(&mut d, SHIP_GONE);
        d.died(t);
        assert!(d.take_cause(t + 1_000).is_none(), "waits for the log");
        assert_eq!(d.take_cause(t + WAIT_MS).unwrap().text, "Cause not recorded by the game");
    }

    #[test]
    fn killed_by_a_player_hides_the_name_for_streamers() {
        let mut d = DeathTracker::default();
        feed(&mut d, LOGIN);
        let t = feed(&mut d, OLD_DEATH);
        d.died(t);
        let c = d.take_cause(t).unwrap();
        assert_eq!(c.text, "Killed by Raider (behr rifle ballistic, bullet)");
        assert_eq!(c.safe_text, "Killed by a player (behr rifle ballistic, bullet)");
    }

    #[test]
    fn suffocated_when_out_of_oxygen() {
        let mut d = DeathTracker::default();
        d.frame(None, Some(2.0));
        d.died(1_000);
        assert_eq!(d.take_cause(1_000 + WAIT_MS).unwrap().text, "Suffocated");
    }
}
