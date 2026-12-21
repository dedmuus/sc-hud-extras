//! Which game toggles are on, so a phone deck can light its buttons the way the game shows them.
//! Uses the field catalog's own action bindings (`access = { Toggle = ... }` in fields.toml).

use std::collections::BTreeMap;

use sc_field_catalog::{Access, Value, FIELDS};
use sc_telemetry_proto::v1::TelemetryStreamResponse;

/// Action name → whether the state it flips is on now. Actions with no data in the frame are left
/// out, so a button stays neutral instead of showing "off".
#[must_use]
pub fn states(frame: &TelemetryStreamResponse) -> BTreeMap<&'static str, bool> {
    let mut out = BTreeMap::new();
    for def in FIELDS.iter() {
        let Access::Toggle { action, invert } = def.access else { continue };
        let Some(on) = def.read(frame).and_then(is_on) else { continue };
        out.insert(action, on != invert);
    }
    out
}

fn is_on(value: Value<'_>) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(b),
        Value::Availability { enabled, active } => enabled.then_some(active),
        Value::Enum { name: Some(name), .. } => match name {
            "DEPLOYED" | "DEPLOYING" | "OPENED" | "LOCKED" => Some(true),
            "RETRACTED" | "RETRACTING" | "CLOSED" | "UNLOCKED" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{VehicleFrame, VehicleState};

    #[test]
    fn lights_on_and_unknown_left_out() {
        let frame = TelemetryStreamResponse {
            vehicle: Some(VehicleFrame {
                state: Some(VehicleState { lights_enabled: true, ..VehicleState::default() }),
            }),
            ..TelemetryStreamResponse::default()
        };
        let s = states(&frame);
        assert_eq!(s.get("v_lights"), Some(&true));
        // No gear data in the frame: no entry, not "off".
        assert_eq!(s.get("v_toggle_landing_system"), None);
    }

    #[test]
    fn empty_frame_has_no_states() {
        assert!(states(&TelemetryStreamResponse::default()).is_empty());
    }
}
