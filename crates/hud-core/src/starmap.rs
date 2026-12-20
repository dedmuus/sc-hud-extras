//! Star map places with positions and services, read from the player's own install (see the
//! `gamedata` crate). Used for the nearest refuel/repair and for ordering hauling stops by
//! distance. Everything is optional: without the data the HUD works as before.

use serde::{Deserialize, Serialize};

use crate::hauling::normalise;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlace {
    pub name: String,
    pub system: String,
    pub pos: [f64; 3],
    pub services: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StarMap {
    #[serde(default)]
    pub build: String,
    pub places: Vec<MapPlace>,
    /// Ships with cargo grids.
    #[serde(default)]
    pub ships: Vec<crate::holdplan::ShipHold>,
}

/// The closest place with refuel and repair.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Nearest {
    pub name: String,
    /// Formatted like the game's HUD, or "here".
    pub distance: String,
}

impl StarMap {
    /// The place with this name: an exact match first, then one name containing the other,
    /// shortest name first (so "microTech" doesn't land on "microTech Logistics Depot").
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&MapPlace> {
        let key = normalise(name);
        if key.len() < 3 {
            return None;
        }
        self.places.iter().find(|p| normalise(&p.name) == key).or_else(|| {
            self.places
                .iter()
                .filter(|p| {
                    let n = normalise(&p.name);
                    n.contains(&key) || key.contains(&n)
                })
                .min_by_key(|p| p.name.len())
        })
    }

    /// The cargo grids of a ship by its class: an exact match, or the longest class the given
    /// one starts with (a variant such as "MISC_Hull_A_Something" uses the Hull A).
    #[must_use]
    pub fn hold(&self, class: &str) -> Option<&crate::holdplan::ShipHold> {
        let lower = class.to_ascii_lowercase();
        self.ships.iter().find(|s| s.class.eq_ignore_ascii_case(class)).or_else(|| {
            self.ships
                .iter()
                .filter(|s| !s.class.is_empty() && lower.starts_with(&s.class.to_ascii_lowercase()))
                .max_by_key(|s| s.class.len())
        })
    }

    /// The innermost place of a location path (system first) that the map knows.
    #[must_use]
    pub fn locate(&self, path: &[String]) -> Option<&MapPlace> {
        path.iter().skip(1).rev().find_map(|name| self.find(name))
    }

    #[must_use]
    pub fn distance(&self, a: &str, b: &str) -> Option<f64> {
        let (a, b) = (self.find(a)?, self.find(b)?);
        (a.system == b.system).then(|| dist(a.pos, b.pos))
    }

    /// Nearest refuel/repair from the player's location path.
    #[must_use]
    pub fn nearest_services(&self, path: &[String]) -> Option<Nearest> {
        let here = self.locate(path)?;
        if here.services {
            return Some(Nearest { name: here.name.clone(), distance: "here".into() });
        }
        self.places
            .iter()
            .filter(|p| p.services && p.system == here.system)
            .map(|p| (p, dist(p.pos, here.pos)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(p, d)| Nearest { name: p.name.clone(), distance: crate::panels::distance(d) })
    }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
pub(crate) fn sample() -> StarMap {
    let place = |name: &str, x: f64, services: bool| MapPlace { name: name.into(), system: "Stanton".into(), pos: [x, 0.0, 0.0], services };
    StarMap {
        build: "test".into(),
        places: vec![
            place("microTech", 0.0, false),
            place("microTech Logistics Depot S4LD13", 1.0e6, false),
            place("Port Tressler", 2.0e6, true),
            place("Everus Harbor", 40.0e9, true),
            place("Seraphim Station", 20.0e9, true),
            place("Shubin Mining Facility SM0-10", 1.5e6, false),
        ],
        ships: vec![crate::holdplan::ShipHold {
            class: "MISC_Hull_A".into(),
            name: "MISC Hull A".into(),
            racks: vec![crate::holdplan::Rack { length: 4, width: 2, height: 2 }; 4],
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn finds_places_by_game_names() {
        let map = sample();
        assert_eq!(map.find("microTech").unwrap().name, "microTech");
        assert_eq!(map.find("port tressler").unwrap().name, "Port Tressler");
        assert_eq!(map.locate(&path(&["Stanton", "microTech", "Shubin Mining Facility SM0-10"])).unwrap().name, "Shubin Mining Facility SM0-10");
        assert!(map.find("xx").is_none());
    }

    #[test]
    fn ship_holds_by_class() {
        let map = sample();
        assert_eq!(map.hold("misc_hull_a").unwrap().name, "MISC Hull A");
        assert_eq!(map.hold("MISC_Hull_A_PU_AI_CIV").unwrap().class, "MISC_Hull_A");
        assert!(map.hold("AEGS_Gladius").is_none());
    }

    #[test]
    fn nearest_refuel() {
        let map = sample();
        let near = map.nearest_services(&path(&["Stanton", "microTech", "Shubin Mining Facility SM0-10"])).unwrap();
        assert_eq!(near.name, "Port Tressler");
        assert_eq!(near.distance, crate::panels::distance(0.5e6));
        assert_eq!(map.nearest_services(&path(&["Stanton", "microTech", "Port Tressler"])).unwrap().distance, "here");
        assert!(map.nearest_services(&path(&["Pyro"])).is_none());
    }
}
