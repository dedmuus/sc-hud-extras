//! A scripted session for the mock game server: load in, walk, sit down, jump, stand up mid-jump,
//! open the pause menu, arrive on foot.
//!
//! | Time (s) | What happens |
//! |---|---|
//! | 0–4 | Loading screen |
//! | 4– | Tracking a contract that ends at 125 s (deadline alert from 65 s); debug info on |
//! | 4–12 | On foot at Port Tressler |
//! | 12 | Sits in the pilot seat |
//! | 16 | Leaves the armistice zone (toast) |
//! | 16–22 | Quantum drive aligning to Everus Harbor |
//! | 22–40 | Quantum travel, ETA counting down from 95 s |
//! | 12–40 | Hydrogen fuel falls from 45% (range warning under 40%); quantum fuel falls during travel |
//! | 30–33 | Missile warning on the ship's annunciator (red alert) |
//! | 40 | Leaves the seat mid-jump (vehicle data stops) |
//! | 70–75 | Pause menu open |
//! | ≈117 | Planned arrival |
//! | 100–108 | Unbreathable air, blood oxygen falling (helmet warning) |
//! | 120 | Location changes to Everus Harbor: Hurston jurisdiction, armistice (toasts) |
//! | 125 | Contract paid: +12,500 aUEC (toast) |
//! | 128 / 130 / 132 | Downed, died, respawned (toasts) |
//! | 135 | End (the mock repeats the last frame) |

use sc_telemetry_proto::v1::{
    game_event::GameEventType, ActorCrewRole, ActorFrame, ActorLocation, ActorLocomotionState,
    ActorOperatorMode, ActorState, ActorVitals, EventsFrame, FrameHeader, GameEvent, GameFrame,
    GameState, Gauge, LocationName, QuantumTravelState, TelemetryStreamResponse, VehicleFrame,
    vehicle_annunciator::AnnunciatorState, ActorContract, ActorEnvironment, ContractDetails,
    ContractObjective, GameDebugInfo, NetworkStats, ServerPerformance, VehicleAnnunciator,
    VehicleFlight, VehicleFlightInstruments, VehicleQuantumTravel, VehicleState,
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

    let airless = (100.0..108.0).contains(&t);
    let oxygen = if airless {
        100.0 - 3.0 * (t - 100.0) as f32
    } else if (108.0..115.0).contains(&t) {
        (76.0 + 4.0 * (t - 108.0) as f32).min(100.0)
    } else {
        100.0
    };
    let contract_done = t >= 125.0;
    let actor = ActorFrame {
        vitals: Some(ActorVitals {
            health: Some(Gauge {
                current: 100.0,
                max: 100.0,
            }),
            oxygen: Some(Gauge {
                current: oxygen,
                max: 100.0,
            }),
            hunger: Some(Gauge {
                current: 22.0,
                max: 100.0,
            }),
            thirst: Some(Gauge {
                current: 70.0,
                max: 100.0,
            }),
            body_temperature: Some(Gauge {
                current: 36.9,
                max: 45.0,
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
            tracked_contract: Some(ActorContract {
                revision: if contract_done { 2 } else { 1 },
                details: Some(ContractDetails {
                    contract_id: "mock-delivery".to_owned(),
                    title: "Mock delivery: medical supplies".to_owned(),
                    giver_name: "Mock Logistics".to_owned(),
                    current_objective: Some(ContractObjective {
                        text: if contract_done {
                            "Contract complete".to_owned()
                        } else {
                            "Deliver 2 boxes to Everus Harbor".to_owned()
                        },
                    }),
                    objectives_completed: u32::from(contract_done),
                    objectives_total: 1,
                    ends_at_unix_ms: Some(START_MS + 125_000),
                }),
            }),
            ..ActorState::default()
        }),
        environment: Some(ActorEnvironment {
            breathable_atmosphere: !airless,
            external_temperature: if airless { -40.0 } else { 21.0 },
            ambient_radiation_rate: 0.0,
        }),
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
                lights_enabled: true,
                flight: Some(VehicleFlight {
                    instruments: Some(VehicleFlightInstruments {
                        speed: if t < 16.0 { 120.0 } else { 0.0 },
                        hydrogen_fuel: (0.45 - 0.003 * (t - 12.0)) as f32,
                        quantum_fuel: Some(if t < TRAVEL_START_S {
                            0.42
                        } else {
                            (0.42 - 0.004 * (t - TRAVEL_START_S)) as f32
                        }),
                        ..VehicleFlightInstruments::default()
                    }),
                    ..VehicleFlight::default()
                }),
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
            debug: Some(GameDebugInfo {
                fps: 58.0 + (t.sin() * 4.0) as f32,
                frame_time_ms: 17.2,
                main_thread_ms: 12.0,
                render_thread_ms: 9.0,
                gpu_ms: Some(11.5),
                vram: None,
                network: Some(NetworkStats {
                    ping_ms: 42.0,
                    packet_loss_percent: 0.0,
                    bits_per_second_in: 0,
                    bits_per_second_out: 0,
                }),
                server: Some(ServerPerformance {
                    fps: 30.0,
                    ..ServerPerformance::default()
                }),
                universe_time_unix_ms: START_MS + index * FRAME_MS,
                shard_id: Some("mock-eu-001".to_owned()),
                shard_name: Some("MOCK-EU-001".to_owned()),
            }),
        }),
        actor: Some(actor),
        vehicle,
        events,
        ..TelemetryStreamResponse::default()
    }
}

/// Game-log lines for the mock run, as (seconds into the scenario, line). Same formats as
/// the real `Game.log`.
#[must_use]
pub fn log_lines() -> Vec<(i64, String)> {
    const MISSION: &str = "00000000-0000-4000-8000-00000000c0de";
    let stamp = |s: i64| {
        let ms = START_MS + s * 1000;
        let days = ms.div_euclid(86_400_000);
        let rem = ms.rem_euclid(86_400_000);
        let (y, m, d) = civil_from_days(days);
        format!(
            "<{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z>",
            rem / 3_600_000,
            rem / 60_000 % 60,
            rem / 1000 % 60,
            rem % 1000
        )
    };
    let note = |s: i64, text: &str, objective: &str| {
        (
            s,
            format!(
                "{} [Notice] <SHUDEvent_OnNotification> Added notification \"{text}\" [1] to queue. New queue size: 1, MissionId: [{MISSION}], ObjectiveId: [{objective}] [Team_CoreGameplayFeatures][Missions][Comms]",
                stamp(s)
            ),
        )
    };
    let stop = |s: i64, pickup: bool, place: &str, code: &str, n: u32| {
        (
            s,
            format!(
                "{} [Notice] <CreateHaulingObjectiveHandler> {} created - [Cient] sourcename: HaulCargo_AtoB_Mock, missionId: {MISSION}, locationName: {place} [{code}], locationHash: 1, locationSuperGUID: x, objectiveId: d_1_mockcargo_{}_{n}, objectiveTokenDebugName: Hauling [Team_MissionFeatures][Missions]",
                stamp(s),
                if pickup { "Pick" } else { "Dropoff" },
                if pickup { "-1" } else { "0" }
            ),
        )
    };
    // A second contract (B) sharing the pick-up, so hauling mode has a route to merge.
    let second = |(s, line): (i64, String)| (s, line.replace(MISSION, "00000000-0000-4000-8000-0000000b0b0b").replace("mockcargo", "mockice"));
    let mut lines = vec![
        stop(4, true, "Port Tressler", "RestStop_Stanton_4_PortTressler", 0),
        stop(4, false, "Everus Harbor", "RestStop_Stanton_1_EverusHarbor", 0),
        note(5, "Contract Accepted:  Mock delivery: medical supplies <EM4>[100 Rep]</EM4>: ", ""),
        note(5, "New Objective: Deliver 0/2 SCU of Medical Supplies to Everus Harbor: ", "dropoff_mockcargo_0"),
        note(124, "Objective Complete: Deliver 2/2 SCU of Medical Supplies to Everus Harbor: ", "dropoff_mockcargo_0"),
        note(124, "Contract Complete: Mock delivery: medical supplies <EM4>[100 Rep]</EM4>: ", ""),
    ];
    lines.extend(
        [
            stop(6, true, "Port Tressler", "RestStop_Stanton_4_PortTressler", 0),
            stop(6, false, "Seraphim Station", "RestStop_Stanton_3_Seraphim", 0),
            note(7, "Contract Accepted:  Mock haul: pressurized ice <EM4>[100 Rep]</EM4>: ", ""),
            note(7, "New Objective: Deliver 0/4 SCU of Pressurized Ice to Seraphim Station: ", "dropoff_mockcargo_0"),
        ]
        .into_iter()
        .map(second),
    );
    lines
}

/// The date for a count of days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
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
        let mut alert_ids = Vec::new();
        let mut titles = Vec::new();
        for frame in quantum_seat_leave() {
            core.absorb(&frame, 0);
            let snap = core.snapshot();
            for a in &snap.alerts {
                if !alert_ids.contains(&a.id) {
                    alert_ids.push(a.id);
                }
            }
            if let Some(t) = &snap.title {
                if titles.last() != Some(&t.place) {
                    titles.push(t.place.clone());
                }
            }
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
        use crate::alerts::AlertId as A;
        for id in [A::FuelLow, A::QuantumFuelLow, A::HelmetOff, A::ContractDeadline, A::QuantumArrivalSoon] {
            assert!(alert_ids.contains(&id), "missing {id:?} in {alert_ids:?}");
        }
        assert_eq!(titles, vec!["Port Tressler".to_owned(), "Everus Harbor".to_owned()]);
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
