//! A scripted session for the mock game server: load in, walk, sit down, jump, stand up mid-jump,
//! open the pause menu, arrive on foot.
//!
//! | Time (s) | What happens |
//! |---|---|
//! | 0–4 | Loading screen |
//! | 4–12 | On foot at Port Tressler |
//! | 12 | Sits in the pilot seat |
//! | 16 | Leaves the armistice zone (toast) |
//! | 16–22 | Quantum drive aligning to Everus Harbor |
//! | 22–40 | Quantum travel, ETA counting down from 95 s |
//! | 30–33 | Missile warning on the ship's annunciator (red alert) |
//! | 40 | Leaves the seat mid-jump (vehicle data stops) |
//! | 70–75 | Pause menu open |
//! | ≈117 | Planned arrival |
//! | 120 | Location changes to Everus Harbor: Hurston jurisdiction, armistice (toasts) |
//! | 125 | Contract paid: +12,500 aUEC (toast) |
//! | 128 / 130 / 132 | Downed, died, respawned (toasts) |
//! | 135 | End (the mock repeats the last frame) |

use sc_telemetry_proto::v1::{
    game_event::GameEventType, ActorCrewRole, ActorFrame, ActorLocation, ActorLocomotionState,
    ActorOperatorMode, ActorState, ActorVitals, EventsFrame, FrameHeader, GameEvent, GameFrame,
    GameState, Gauge, LocationName, QuantumTravelState, TelemetryStreamResponse, VehicleFrame,
    vehicle_annunciator::AnnunciatorState, VehicleAnnunciator, VehicleQuantumTravel, VehicleState,
    VehicleType,
};

/// Time between frames.
pub const FRAME_MS: i64 = 100;
/// Length of the scenario.
pub const LENGTH_S: i64 = 135;
/// Game time of the first frame.
pub const START_MS: i64 = 1_800_000_000_000;

const ETA_START_S: f32 = 95.0;
const TRAVEL_START_S: f64 = 22.0;
const SPEED_M_PER_S: f64 = 2.0e8;

fn place(id: &str, name: &str) -> LocationName {
    LocationName {
        id: id.to_owned(),
        display_name: name.to_owned(),
    }
}

fn event(kind: GameEventType) -> Option<EventsFrame> {
    Some(EventsFrame {
        events: vec![GameEvent { r#type: kind as i32 }],
    })
}

/// All frames of the scenario, one every [`FRAME_MS`].
#[must_use]
pub fn quantum_seat_leave() -> Vec<TelemetryStreamResponse> {
    let count = LENGTH_S * 1000 / FRAME_MS;
    (0..count).map(frame_at).collect()
}

#[allow(clippy::cast_precision_loss, clippy::cast_sign_loss, clippy::too_many_lines)]
fn frame_at(index: i64) -> TelemetryStreamResponse {
    let t = (index * FRAME_MS) as f64 / 1000.0;
    let header = Some(FrameHeader {
        sequence: index as u64,
        game_time_unix_ms: START_MS + index * FRAME_MS,
    });

    if t < 4.0 {
        return TelemetryStreamResponse {
            header,
            game: Some(GameFrame {
                state: GameState::Loading as i32,
                ..GameFrame::default()
            }),
            ..TelemetryStreamResponse::default()
        };
    }

    let seated = (12.0..40.0).contains(&t);
    let at_destination = t >= 120.0;
    let in_quantum = t >= 16.0 && !at_destination;
    let hierarchy = if at_destination {
        vec![
            place("stanton", "Stanton"),
            place("hurston", "Hurston"),
            place("everus-harbor", "Everus Harbor"),
        ]
    } else if in_quantum {
        vec![place("stanton", "Stanton")]
    } else {
        vec![
            place("stanton", "Stanton"),
            place("microtech", "microTech"),
            place("port-tressler", "Port Tressler"),
        ]
    };

    let events = if index == 12_000 / FRAME_MS {
        event(GameEventType::ActorEnterSeat)
    } else if index == 40_000 / FRAME_MS {
        event(GameEventType::ActorLeaveSeat)
    } else if index == 128_000 / FRAME_MS {
        event(GameEventType::ActorDowned)
    } else if index == 130_000 / FRAME_MS {
        event(GameEventType::ActorDead)
    } else if index == 132_000 / FRAME_MS {
        event(GameEventType::ActorRespawn)
    } else {
        None
    };

    let operator_mode = if !seated {
        None
    } else if t >= 16.0 {
        Some(ActorOperatorMode::QuantumNavigation as i32)
    } else {
        Some(ActorOperatorMode::Flight as i32)
    };

    let actor = ActorFrame {
        vitals: Some(ActorVitals {
            health: Some(Gauge {
                current: 100.0,
                max: 100.0,
            }),
            oxygen: Some(Gauge {
                current: 100.0,
                max: 100.0,
            }),
            heart_rate: 72.0,
            ..ActorVitals::default()
        }),
        state: Some(ActorState {
            locomotion: if seated {
                ActorLocomotionState::Seated as i32
            } else {
                ActorLocomotionState::OnFoot as i32
            },
            crew_role: if seated {
                ActorCrewRole::Pilot as i32
            } else {
                ActorCrewRole::Unspecified as i32
            },
            seat_name: if seated { "Pilot".to_owned() } else { String::new() },
            operator_mode,
            location: Some(ActorLocation {
                hierarchy,
                jurisdiction: Some(if at_destination {
                    place("hurston-dynamics", "Hurston Dynamics")
                } else {
                    place("microtech-corp", "microTech")
                }),
                armistice_zone: !in_quantum,
            }),
            player_name: "MockPilot".to_owned(),
            uec_balance: if t >= 125.0 { 62_500 } else { 50_000 },
            ..ActorState::default()
        }),
        environment: None,
    };

    let vehicle = seated.then(|| {
        let quantum = if t < 16.0 {
            VehicleQuantumTravel {
                state: QuantumTravelState::Idle as i32,
                ..VehicleQuantumTravel::default()
            }
        } else if t < TRAVEL_START_S {
            let ratio = ((t - 16.0) / 6.0) as f32;
            VehicleQuantumTravel {
                state: QuantumTravelState::Aligning as i32,
                spool_ratio: ratio,
                calibration_ratio: ratio,
                destination: Some(place("everus-harbor", "Everus Harbor")),
                eta_seconds: None,
                remaining_distance_m: Some(f64::from(ETA_START_S) * SPEED_M_PER_S),
            }
        } else {
            let eta = (f64::from(ETA_START_S) - (t - TRAVEL_START_S)).max(0.0);
            #[allow(clippy::cast_possible_truncation)]
            VehicleQuantumTravel {
                state: QuantumTravelState::Traveling as i32,
                spool_ratio: 1.0,
                calibration_ratio: 1.0,
                destination: Some(place("everus-harbor", "Everus Harbor")),
                eta_seconds: Some(eta as f32),
                remaining_distance_m: Some(eta * SPEED_M_PER_S),
            }
        };
        VehicleFrame {
            state: Some(VehicleState {
                name: "Mock Cutlass".to_owned(),
                class_name: "DRAK_Mock_Cutlass".to_owned(),
                manufacturer: "Drake Interplanetary".to_owned(),
                annunciators: Some(VehicleAnnunciator {
                    misl: if (30.0..33.0).contains(&t) {
                        AnnunciatorState::MajorFlashing as i32
                    } else {
                        AnnunciatorState::Nominal as i32
                    },
                    ..VehicleAnnunciator::default()
                }),
                r#type: VehicleType::Spaceship as i32,
                health: Some(1.0),
                quantum_travel: Some(quantum),
                ..VehicleState::default()
            }),
        }
    });

    TelemetryStreamResponse {
        header,
        game: Some(GameFrame {
            state: GameState::InGame as i32,
            menu_open: (70.0..75.0).contains(&t),
            game_mode: "mock".to_owned(),
            debug: None,
        }),
        actor: Some(actor),
        vehicle,
        events,
        ..TelemetryStreamResponse::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        context::Context,
        quantum::{BannerKind, QtSource},
        HudCore,
    };

    #[test]
    fn the_scenario_runs_through_the_latch_to_a_confirmed_arrival() {
        let mut core = HudCore::default();
        let mut saw = Vec::new();
        let mut contexts = Vec::new();
        let mut banners = Vec::new();
        let mut toasts = Vec::new();
        let mut missile = false;
        for frame in quantum_seat_leave() {
            core.absorb(&frame, 0);
            let snap = core.snapshot();
            missile |= snap
                .alerts
                .iter()
                .any(|a| a.id == crate::alerts::AlertId::IncomingMissile);
            for toast in &snap.toasts {
                if !toasts.contains(&toast.kind) {
                    toasts.push(toast.kind);
                }
            }
            if contexts.last() != Some(&snap.context) {
                contexts.push(snap.context);
            }
            if let Some(q) = &snap.quantum {
                let tag = (q.source, q.phase, q.heads_up);
                if saw.last() != Some(&tag) {
                    saw.push(tag);
                }
            }
            if let Some(b) = snap.banner {
                if banners.last().map(|(k, c)| (*k, *c)) != Some((b.kind, b.confirmed)) {
                    banners.push((b.kind, b.confirmed));
                }
            }
        }
        assert_eq!(
            contexts,
            vec![
                Context::Loading,
                Context::OnFoot,
                Context::Pilot,
                Context::OnFoot,
                Context::Paused,
                Context::OnFoot,
            ]
        );
        use crate::quantum::QtPhase::{Aligning, Traveling};
        assert_eq!(
            saw,
            vec![
                (QtSource::Live, Aligning, false),
                (QtSource::Live, Traveling, false),
                (QtSource::Latch, Traveling, false),
                (QtSource::Latch, Traveling, true),
            ]
        );
        assert_eq!(
            banners,
            vec![(BannerKind::Arrived, false), (BannerKind::Arrived, true)]
        );
        assert!(missile);
        use crate::events::ToastKind as T;
        assert_eq!(
            toasts,
            vec![
                T::ArmisticeLeft,
                T::QuantumArrival,
                T::ArmisticeEntered,
                T::Jurisdiction,
                T::Money,
                T::Downed,
                T::Died,
                T::Respawned,
            ]
        );
    }
}
