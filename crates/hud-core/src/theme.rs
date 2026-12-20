//! The overlay's colour: cyan on foot, and while seated the colour of the ship's manufacturer
//! (or the player's own pick for that ship). Warning colours never change.

use std::collections::HashMap;

use sc_telemetry_proto::v1::TelemetryStreamResponse;
use serde::Serialize;

/// The default colour, used on foot and for ships with no colour.
pub const DEFAULT_COLOR: &str = "#39e6ff";

/// Our own colour picks per manufacturer, matched by a word in the manufacturer's name or the
/// class-name prefix. Lower case.
const MANUFACTURERS: &[(&[&str], &str)] = &[
    (&["aegis", "aegs"], "#d8e1ea"),
    (&["anvil", "anvl"], "#7fb2ff"),
    (&["argo", "argo"], "#ffcc4d"),
    (&["aopoa", "xian", "xnaa"], "#8cffb4"),
    (&["banu", "banu"], "#e8a96a"),
    (&["consolidated", "cnou"], "#ffd166"),
    (&["crusader", "crus"], "#79c7ff"),
    (&["drake", "drak"], "#ff9a3c"),
    (&["esperia", "espr"], "#d9b3ff"),
    (&["gatac", "gama"], "#b0ffd6"),
    (&["greycat", "grin"], "#c6d36a"),
    (&["kruger", "krig"], "#ffb38a"),
    (&["misc", "musashi"], "#9fe7d2"),
    (&["mirai", "mrai"], "#ff8fb1"),
    (&["origin", "orig"], "#f2f2f2"),
    (&["roberts", "rsi"], "#5ad1ff"),
    (&["tumbril", "tmbl"], "#c9a46b"),
    (&["vanduul", "vncl"], "#ff6b6b"),
];

/// The ship the player is controlling, as the UI needs it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    pub name: String,
    pub class_name: String,
    pub manufacturer: String,
}

impl Ship {
    #[must_use]
    pub fn from_frame(frame: &TelemetryStreamResponse) -> Option<Self> {
        let state = frame.vehicle.as_ref()?.state.as_ref()?;
        if state.name.is_empty() && state.class_name.is_empty() {
            return None;
        }
        Some(Self {
            name: if state.name.is_empty() {
                state.class_name.clone()
            } else {
                state.name.clone()
            },
            class_name: state.class_name.clone(),
            manufacturer: state.manufacturer.clone(),
        })
    }

    /// The key the player's per-ship colour is saved under.
    #[must_use]
    pub fn key(&self) -> &str {
        if self.class_name.is_empty() {
            &self.name
        } else {
            &self.class_name
        }
    }
}

/// The manufacturer colour for a ship, if we have one.
#[must_use]
pub fn manufacturer_color(ship: &Ship) -> Option<&'static str> {
    let manufacturer = ship.manufacturer.to_lowercase();
    let prefix = ship
        .class_name
        .split('_')
        .next()
        .unwrap_or_default()
        .to_lowercase();
    MANUFACTURERS.iter().find_map(|(keys, color)| {
        keys.iter()
            .any(|key| manufacturer.split_whitespace().any(|w| w == *key) || prefix == *key)
            .then_some(*color)
    })
}

/// The overlay colour: the player's pick for this ship, else the manufacturer's, else cyan.
/// With `follow_ship` off it is always cyan.
#[must_use]
pub fn color_for(ship: Option<&Ship>, follow_ship: bool, overrides: &HashMap<String, String>) -> String {
    let Some(ship) = ship.filter(|_| follow_ship) else {
        return DEFAULT_COLOR.to_owned();
    };
    if let Some(color) = overrides.get(ship.key()).filter(|c| is_hex_color(c)) {
        return color.clone();
    }
    manufacturer_color(ship).unwrap_or(DEFAULT_COLOR).to_owned()
}

/// `#rrggbb`.
#[must_use]
pub fn is_hex_color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ship(name: &str, class: &str, maker: &str) -> Ship {
        Ship {
            name: name.into(),
            class_name: class.into(),
            manufacturer: maker.into(),
        }
    }

    #[test]
    fn manufacturer_by_name_or_class_prefix() {
        assert_eq!(manufacturer_color(&ship("Cutlass Black", "DRAK_Cutlass_Black", "Drake Interplanetary")), Some("#ff9a3c"));
        assert_eq!(manufacturer_color(&ship("Aurora", "RSI_Aurora_MR", "")), Some("#5ad1ff"));
        assert_eq!(manufacturer_color(&ship("Thing", "XYZ_Thing", "Nobody")), None);
    }

    #[test]
    fn override_wins_then_manufacturer_then_default() {
        let drake = ship("Cutlass Black", "DRAK_Cutlass_Black", "Drake Interplanetary");
        let mut overrides = HashMap::new();
        assert_eq!(color_for(Some(&drake), true, &overrides), "#ff9a3c");
        overrides.insert("DRAK_Cutlass_Black".into(), "#00ff00".into());
        assert_eq!(color_for(Some(&drake), true, &overrides), "#00ff00");
        assert_eq!(color_for(Some(&drake), false, &overrides), DEFAULT_COLOR);
        assert_eq!(color_for(None, true, &overrides), DEFAULT_COLOR);
        overrides.insert("DRAK_Cutlass_Black".into(), "green".into());
        assert_eq!(color_for(Some(&drake), true, &overrides), "#ff9a3c");
    }
}
