// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

//! Field catalog definitions and per-frame field readings, as the frontend receives them.

use std::collections::HashMap;

use sc_field_catalog::{FieldDef, Kind, Limits, Surface, Value, FIELDS};
use serde::Serialize;

use crate::proto::TelemetryStreamResponse;

#[derive(Serialize, Clone)]
pub struct JsLimits {
    pub warning: Option<f64>,
    pub danger: Option<f64>,
    pub critical: Option<f64>,
}

impl JsLimits {
    fn from_limits(limits: &Limits) -> Option<Self> {
        (!limits.is_empty()).then_some(Self {
            warning: limits.warning,
            danger: limits.danger,
            critical: limits.critical,
        })
    }
}

#[derive(Serialize, Clone)]
pub struct JsEnumState {
    pub ordinal: i32,
    pub name: &'static str,
}

#[derive(Serialize, Clone)]
pub struct JsFieldDef {
    pub id: &'static str,
    pub label: &'static str,
    pub long_label: Option<&'static str>,
    pub unit: Option<&'static str>,
    /// "scalar", "ratio01", "gauge", "enum", "bool" or "count".
    pub kind: &'static str,
    pub precision: Option<u8>,
    /// Where the reading turns bad as it falls, in display units.
    pub low: Option<JsLimits>,
    /// Where the reading turns bad as it rises, in display units.
    pub high: Option<JsLimits>,
    /// The members of a proto enum field, with the type prefix stripped.
    pub states: Option<Vec<JsEnumState>>,
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Scalar => "scalar",
        Kind::Ratio01 => "ratio01",
        Kind::Gauge => "gauge",
        Kind::Enum => "enum",
        Kind::Bool => "bool",
        Kind::Count => "count",
    }
}

impl From<&FieldDef> for JsFieldDef {
    fn from(def: &FieldDef) -> Self {
        Self {
            id: def.id,
            label: def.label,
            long_label: def.long_label,
            unit: def.unit,
            kind: kind_name(def.kind),
            precision: def.precision,
            low: JsLimits::from_limits(&def.low),
            high: JsLimits::from_limits(&def.high),
            states: def.states().map(|states| {
                states.iter().map(|s| JsEnumState { ordinal: s.ordinal, name: s.name }).collect()
            }),
        }
    }
}

pub fn definitions() -> Vec<JsFieldDef> {
    FIELDS.iter().map(Into::into).collect()
}

/// One catalog field in one frame. A field with no data in the frame has no reading.
#[derive(Serialize, Clone)]
pub struct JsFieldReading {
    /// The catalog text with its unit, for example "1,250 m" or "ON".
    pub text: String,
    /// `text` without the unit, for a layout that shows the unit apart.
    pub bare: String,
    /// The unit at the end of `text`. None when `text` has none, for example "170.0k".
    pub unit: Option<String>,
    /// The number in display units. None for text, enums, bools and sentinels such as "—".
    pub value: Option<f64>,
    /// The maximum of a gauge field, in the same units as `value`.
    pub max: Option<f64>,
    /// Bool and availability fields: true when on.
    pub on: Option<bool>,
    /// "warning", "danger" or "critical" when `value` is at or past a `low` or `high` limit.
    pub level: Option<&'static str>,
}

pub type JsFieldReadings = HashMap<&'static str, JsFieldReading>;

pub fn readings(frame: &TelemetryStreamResponse) -> JsFieldReadings {
    FIELDS
        .iter()
        .filter_map(|def| Some((def.id, reading(def, def.read(frame)?))))
        .collect()
}

fn reading(def: &FieldDef, value: Value<'_>) -> JsFieldReading {
    let text = sc_field_catalog::format(def, value, Surface::Title);
    let numeric = matches!(
        value,
        Value::F32(_) | Value::I32(_) | Value::U32(_) | Value::I64(_) | Value::Gauge { .. }
    );
    let (bare, unit) = if numeric { split_unit(def, &text) } else { (text.as_str(), None) };
    let (bare, unit) = (bare.to_string(), unit.map(str::to_string));
    let (number, max, on) = match value {
        Value::F32(v) => (display_number(def, f64::from(v)), None, None),
        Value::I32(v) => (display_number(def, f64::from(v)), None, None),
        Value::U32(v) => (display_number(def, f64::from(v)), None, None),
        #[allow(clippy::cast_precision_loss)] // the catalog formatter makes the same conversion
        Value::I64(v) => (display_number(def, v as f64), None, None),
        Value::Gauge { current, max } => (
            display_number(def, f64::from(current)),
            display_number(def, f64::from(max)),
            None,
        ),
        Value::Bool(v) => (None, None, Some(v)),
        Value::Availability { enabled, active } => (None, None, Some(enabled && active)),
        Value::Str(_) | Value::Enum { .. } => (None, None, None),
    };
    JsFieldReading {
        level: number.and_then(|n| level(def, n)),
        text,
        bare,
        unit,
        value: number,
        max,
        on,
    }
}

/// Applies the catalog transform. None where the formatter shows a sentinel instead of a number.
fn display_number(def: &FieldDef, raw: f64) -> Option<f64> {
    if !raw.is_finite() || (raw == 0.0 && def.zero_sentinel.is_some()) {
        return None;
    }
    if def.sentinel.is_some_and(|s| s.abs_ge.is_some_and(|limit| raw.abs() >= limit)) {
        return None;
    }
    Some(def.transform.map_or(raw, |t| raw * t.multiply))
}

/// Splits numeric text into number and unit. The unit can differ from the field's, as in "2.50 Gm".
fn split_unit<'a>(def: &FieldDef, text: &'a str) -> (&'a str, Option<&'a str>) {
    // The formatter writes "°" and "%" units with no space: "21.5°C", "73%".
    if let Some(unit) = def.unit.filter(|u| u.starts_with(['°', '%'])) {
        if let Some(bare) = text.strip_suffix(unit) {
            return (bare, Some(&text[bare.len()..]));
        }
    }
    match text.rsplit_once(' ') {
        Some((bare, unit)) if !unit.is_empty() && !unit.contains(|c: char| c.is_ascii_digit()) => {
            (bare, Some(unit))
        }
        _ => (text, None),
    }
}

/// `low` trips at or below a limit, `high` at or above. The worst level wins.
fn level(def: &FieldDef, value: f64) -> Option<&'static str> {
    let at = |pick: fn(&Limits) -> Option<f64>| {
        pick(&def.low).is_some_and(|l| value <= l) || pick(&def.high).is_some_and(|l| value >= l)
    };
    if at(|l| l.critical) {
        Some("critical")
    } else if at(|l| l.danger) {
        Some("danger")
    } else if at(|l| l.warning) {
        Some("warning")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{VehicleFrame, VehiclePowerState, VehicleState};

    #[test]
    fn every_catalog_field_has_a_definition() {
        assert_eq!(definitions().len(), FIELDS.len());
    }

    #[test]
    fn an_empty_frame_has_no_readings() {
        assert!(readings(&TelemetryStreamResponse::default()).is_empty());
    }

    #[test]
    fn a_bool_field_reads_as_on() {
        let frame = TelemetryStreamResponse {
            vehicle: Some(VehicleFrame {
                state: Some(VehicleState {
                    power: Some(VehiclePowerState { shield_generators: true, ..Default::default() }),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };
        let shields = &readings(&frame)["pwr_shields"];
        assert_eq!(shields.text, "ON");
        assert_eq!(shields.on, Some(true));
        assert_eq!(shields.value, None);
    }

    #[test]
    fn the_unit_is_split_as_shown() {
        let dist = sc_field_catalog::field("qt_dist").expect("qt_dist is in fields.toml");
        assert_eq!(split_unit(dist, "2.50 Gm"), ("2.50", Some("Gm")));
        assert_eq!(split_unit(dist, "850 m"), ("850", Some("m")));
        let temp = sc_field_catalog::field("ext_temp").expect("ext_temp is in fields.toml");
        assert_eq!(split_unit(temp, "21.5°C"), ("21.5", Some("°C")));
        assert_eq!(split_unit(temp, "\u{2014}"), ("\u{2014}", None));
    }

    #[test]
    fn limits_pick_the_worst_level() {
        let def = FIELDS
            .iter()
            .find(|d| d.high.is_empty() && d.low.critical.is_some() && d.low.warning.is_some())
            .expect("a field with only low limits, critical and warning");
        let (critical, warning) = (def.low.critical.unwrap(), def.low.warning.unwrap());
        assert_eq!(level(def, critical), Some("critical"));
        assert_eq!(level(def, warning), Some("warning"));
        assert_eq!(level(def, warning + 1.0), None);
    }
}
