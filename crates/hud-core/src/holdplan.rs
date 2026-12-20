//! Hold plan: which contract's cargo goes in which part of the ship's cargo grid, so each
//! stop's crates come out together. Racks come from the player's own game files (see
//! `shipdata`); this module only packs.
//!
//! The plan works in stacks: a rack seen from above is `length × width` stacks, each
//! `height` SCU tall. A stack holds one contract only, so unloading at a stop never digs
//! under another contract's crates. Contracts delivered last are loaded first, deepest in.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rack {
    pub length: u32,
    pub width: u32,
    pub height: u32,
}

impl Rack {
    fn stacks(&self) -> u32 {
        self.length * self.width
    }
    fn scu(&self) -> u32 {
        self.stacks() * self.height
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipHold {
    /// The entity class, as telemetry names the ship ("MISC_Hull_A").
    #[serde(default)]
    pub class: String,
    pub name: String,
    pub racks: Vec<Rack>,
}

impl ShipHold {
    #[must_use]
    pub fn scu(&self) -> u32 {
        self.racks.iter().map(Rack::scu).sum()
    }
}

/// One contract's cargo, in delivery order (first delivered first).
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    pub letter: char,
    pub color: String,
    pub scu: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RackPlan {
    pub length: u32,
    pub width: u32,
    pub height: u32,
    /// One entry per stack, row by row along the length: the contract letter, or None if empty.
    pub stacks: Vec<Option<char>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldPlan {
    pub ship: String,
    pub racks: Vec<RackPlan>,
    /// Letter and colour of each contract placed, for the legend.
    pub legend: Vec<(char, String)>,
    /// SCU that didn't fit.
    pub overflow: u32,
    pub free: u32,
}

/// Packs the loads into the ship's racks.
///
/// The last delivery goes in first and takes whole racks where it can, biggest rack first;
/// what is left of it shares a rack in whole stacks. Earlier deliveries follow, so they end up
/// in the racks nearest the front of the list (the order the ship data gives, ramp side first).
#[must_use]
pub fn plan(ship: &ShipHold, loads: &[Load]) -> HoldPlan {
    let mut racks: Vec<RackPlan> = ship
        .racks
        .iter()
        .map(|r| RackPlan { length: r.length, width: r.width, height: r.height, stacks: vec![None; r.stacks() as usize] })
        .collect();
    // Fill from the back of the rack list: deepest racks first.
    let mut order: Vec<usize> = (0..racks.len()).collect();
    order.reverse();
    let mut overflow = 0;
    for load in loads.iter().rev() {
        let mut left = load.scu;
        // Whole empty racks that this load fills at least half of, biggest first.
        let mut whole: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| racks[i].stacks.iter().all(Option::is_none))
            .collect();
        whole.sort_by_key(|&i| std::cmp::Reverse(ship.racks[i].scu()));
        for i in whole {
            let cap = ship.racks[i].scu();
            if left >= cap || left * 2 >= cap {
                left = left.saturating_sub(fill(&mut racks[i], load.letter, left));
            }
            if left == 0 {
                break;
            }
        }
        // The rest in free stacks, deepest rack first.
        for &i in &order {
            if left == 0 {
                break;
            }
            left = left.saturating_sub(fill(&mut racks[i], load.letter, left));
        }
        overflow += left;
    }
    let used: u32 = racks
        .iter()
        .map(|r| r.stacks.iter().filter(|s| s.is_some()).count() as u32 * r.height)
        .sum();
    HoldPlan {
        ship: ship.name.clone(),
        racks,
        legend: loads.iter().map(|l| (l.letter, l.color.clone())).collect(),
        overflow,
        free: ship.scu().saturating_sub(used),
    }
}

/// Puts up to `scu` into the rack's empty stacks; returns the SCU placed.
fn fill(rack: &mut RackPlan, letter: char, scu: u32) -> u32 {
    let mut placed = 0;
    for stack in rack.stacks.iter_mut().filter(|s| s.is_none()) {
        if placed >= scu {
            break;
        }
        *stack = Some(letter);
        placed += rack.height;
    }
    placed.min(scu)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(letter: char, scu: u32) -> Load {
        Load { letter, color: "#fff".into(), scu }
    }

    fn hull_like() -> ShipHold {
        let rack = Rack { length: 4, width: 2, height: 2 };
        ShipHold { class: "TEST_Hull".into(), name: "Test hull".into(), racks: vec![rack.clone(), rack.clone(), rack.clone(), rack] }
    }

    #[test]
    fn last_delivery_goes_deepest_in_whole_racks() {
        let plan = plan(&hull_like(), &[load('A', 16), load('B', 16)]);
        assert!(plan.racks[3].stacks.iter().all(|s| *s == Some('B')), "B is delivered last, so it goes in first, deepest");
        assert!(plan.racks[2].stacks.iter().all(|s| *s == Some('A')));
        assert_eq!(plan.free, 32);
        assert_eq!(plan.overflow, 0);
    }

    #[test]
    fn stacks_never_mix_and_overflow_is_counted() {
        let plan = plan(&hull_like(), &[load('A', 5), load('B', 60)]);
        // B (delivered last) goes in first and leaves two 2-SCU stacks; A never shares one.
        let a: usize = plan.racks.iter().flat_map(|r| &r.stacks).filter(|s| **s == Some('A')).count();
        assert_eq!(a, 2, "only 4 SCU of stacks were left for A");
        assert_eq!(plan.overflow, 1);
        assert_eq!(plan.free, 0);
    }
}
