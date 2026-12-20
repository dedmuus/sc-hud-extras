// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

export interface Availability { enabled: boolean; active: boolean; }
export interface Gauge { current: number; max: number; }

export interface AxisFeedback { resistance: number; damping: number; }
export interface FeedbackAxes { x: AxisFeedback; y: AxisFeedback; z: AxisFeedback; }
export interface ForceFeedbackFrame { angular: FeedbackAxes; linear: FeedbackAxes; gunfire: number; stick_shaker: number; }

export interface ActorVitals { health: Gauge; oxygen: Gauge; hunger: Gauge; thirst: Gauge; body_temperature: Gauge; heart_rate: number; gravity: number; pressure: number; intoxication_level: number; }
export interface ActorEnvironment { external_temperature: number; ambient_radiation_rate: number; breathable_atmosphere: boolean; }
export type ActorOperatorMode = "unspecified" | "inactive" | "flight" | "combat" | "turret" | "missile" | "scanning" | "mining" | "quantum_navigation" | "refuel" | "salvage";
/** display_name is localized; id is the stable star map record name. */
export interface LocationName { id: string; display_name: string; }
/** hierarchy is outermost first: system, planet, moon, then the local location. It is empty while unknown. */
export interface ActorLocation { hierarchy: LocationName[]; jurisdiction: LocationName | null; armistice_zone: boolean; }
/** Text is localized. ends_at_unix_ms is null when the contract has no time limit. */
export interface ContractDetails { contract_id: string; title: string; giver_name: string; current_objective: string | null; objectives_completed: number; objectives_total: number; ends_at_unix_ms: number | null; }
/** details are the last ones received. They belong to an older revision while pending is true. */
export interface TrackedContract { revision: number; details: ContractDetails | null; pending: boolean; }
export interface ActorState { locomotion: string; crew_role: string; seat_name: string; uec_balance: number; operator_mode: ActorOperatorMode | null; location: ActorLocation | null; tracked_contract: TrackedContract | null; crime_stat: number; player_name: string; }
export interface ActorFrame { vitals: ActorVitals; state: ActorState; environment: ActorEnvironment; }

export interface VehicleDoorState { open_state: string; lock_state: string; }
export interface VehicleAnnunciator { pwr: string; wpn: string; thr: string; shld: string; cool: string; qdrv: string; radr: string; prox: string; hit: string; misl: string; }
export interface VehicleFlightSettings { ifcs_coupled: Availability; ifcs_esp: Availability; ifcs_gravity_compensation: Availability; ifcs_g_safe: Availability; ifcs_cruise_mode: Availability; ifcs_spacebreak_enables_boost: boolean; ifcs_speed_limiter: Availability; ifcs_proximity_assist: Availability; ifcs_proximity_assist_landing: Availability; ifcs_stability: Availability; ifcs_core: Availability; advanced_hud_enabled_scm: boolean; advanced_hud_enabled_nav: boolean; advanced_hud_labels: boolean; course_prediction: boolean; ifcs_wind_compensation: Availability; ifcs_g_safe_disabled_by_boost: boolean; ifcs_command_behaviour: Availability; flight_light_amplification: boolean; }
export interface VehicleFlightState { is_landed: boolean; gear: string | null; vtol: string | null; transformation: string | null; }
export interface VehicleThrusterBoost { engaged: boolean; output: number; reserves: number; critical: boolean; }
export interface VehicleFlightInstruments { speed: number; hydrogen_fuel: number; quantum_fuel: number | null; g_meter: Gauge | null; boost: VehicleThrusterBoost; altitude: number | null; radar_altitude: number; vertical_speed_indicator: number; atmospheric_density: number; heading: number; }
export interface VehicleFlight { state: VehicleFlightState; settings: VehicleFlightSettings; instruments: VehicleFlightInstruments; }
export interface VehiclePowerState { powerplants: boolean; engines: boolean; weapons: boolean; coolers: boolean; life_support: boolean; gravity_generators: boolean; sensors: boolean; shield_generators: boolean; shield_emitters: boolean; }
export interface VehicleState { name: string; class_name: string; manufacturer: string; vehicle_type: string; lights_enabled: boolean; doors: VehicleDoorState | null; annunciators: VehicleAnnunciator | null; flight: VehicleFlight | null; power: VehiclePowerState | null; shields: VehicleShields | null; health: number | null; master_mode: VehicleMasterModeState | null; quantum_travel: VehicleQuantumTravel | null; }
export type QuantumTravelState = "unspecified" | "off" | "idle" | "aligning" | "traveling" | "cooldown";
/** Ratios are 0 to 1. destination is set only while aligning or traveling; eta and distance only while traveling. */
export interface VehicleQuantumTravel { state: QuantumTravelState; spool_ratio: number; calibration_ratio: number; destination: LocationName | null; eta_seconds: number | null; remaining_distance_m: number | null; }
/** faces is Front, Back, Left, Right; length 1 (bubble), 2 (front/back) or 4 (quadrant). */
export interface VehicleShields { level: number; faces: number[]; }
/** "unspecified" is also how SC reports master modes not in the enum (e.g. SMP). */
export type VehicleMasterMode = "unspecified" | "navigation" | "scm" | "stealth";
export interface VehicleMasterModeState { mode: VehicleMasterMode; spooled: boolean; }
export interface VehicleFrame { state: VehicleState; }

export interface WeaponsSettings { fallback_convergence_distance: boolean; magnified_ui: boolean; precision_lines: boolean; staggered_fire: boolean; use_lag_pips: boolean; use_single_pips: boolean; use_fading_pips: boolean; gimbals_locked: boolean; }
export interface WeaponState { name: string; is_powered: boolean; ready_to_fire: boolean; contained_in_preset: boolean; }
export interface Countermeasures { cm_type: string; amount: number; }
export interface WeaponsFrame { settings: WeaponsSettings; preset_index: number; preset_name: string; weapons: WeaponState[]; countermeasures: Countermeasures[]; }

export interface GameEvent { event_type: string; }
export interface EventsFrame { events: GameEvent[]; }

export interface TurretFrame { light_amplification: boolean; }

export type GameState = "unspecified" | "front_end" | "loading" | "in_game";
export interface VideoMemory { used_mb: number; budget_mb: number; }
export interface NetworkStats { ping_ms: number; packet_loss_percent: number; bits_per_second_in: number; bits_per_second_out: number; }
export interface ServerPerformance { fps: number; min_frame_time_ms: number; max_frame_time_ms: number; hitch_count: number; }
export interface GameDebugInfo { fps: number; frame_time_ms: number; main_thread_ms: number; render_thread_ms: number; gpu_ms: number | null; vram: VideoMemory | null; network: NetworkStats | null; server: ServerPerformance | null; universe_time_unix_ms: number; shard_id: string | null; shard_name: string | null; }
/** game_mode is empty when unknown. */
export interface GameFrame { state: GameState; menu_open: boolean; game_mode: string; debug: GameDebugInfo | null; }

/** actor holds default values while has_actor is false. */
export interface FrameHeader { sequence: number; game_time_unix_ms: number; }
// ── Field catalog readings (crates/sc-field-catalog, fields.toml) ──
export type FieldLevel = "warning" | "danger" | "critical";
/** One catalog field in one frame. See src-tauri/src/catalog.rs. */
export interface FieldReading {
  /** Catalog text with the unit, for example "1,250 m", "ON" or "QUANTUM TRAVEL". */
  text: string;
  /** `text` without the unit, for a layout that shows the unit apart. */
  bare: string;
  /** The unit at the end of `text`, as shown ("km", "Gm", "°C"). Null when `text` has no unit. */
  unit: string | null;
  /** Number in display units, after the catalog transform. Null for text, enums, bools and sentinels. */
  value: number | null;
  /** Gauge maximum, in the units of `value`. */
  max: number | null;
  /** Bool and availability fields: true when on. */
  on: boolean | null;
  level: FieldLevel | null;
}

export interface TelemetryFrame { header: FrameHeader; has_actor: boolean; game: GameFrame; actor: ActorFrame; vehicle: VehicleFrame; weapons: WeaponsFrame; events: EventsFrame; force_feedback: ForceFeedbackFrame; turret: TurretFrame; /** Catalog readings by field id. A field with no data in the frame is absent. */ fields: Record<string, FieldReading>; }

// ── Triggerable game actions (unary RPCs) ──
export interface TriggerableAction { action_name: string; category: string; holdable: boolean; }

/** Mirrors sc.game.telemetry.v1.TriggerGameActionStatus, lowercased by the backend. */
export type TriggerStatus =
  | "ok"
  | "unknown_action"
  | "map_inactive"
  | "rate_limited"
  | "failed"
  | "hold_not_allowed"
  | "filtered"
  | "unspecified";

export interface TriggerResult { status: TriggerStatus; message: string; }

/**
 * Rejected unary RPC, as thrown by `invoke` (mirrors Rust `JsRpcError`).
 * `code` is the gRPC status name ("Unimplemented", …) or "Local" for failures
 * that never reached the wire; `detail` is the transport cause chain, if any.
 */
export interface RpcError {
  rpc: string;
  code: string;
  code_num: number;
  message: string;
  detail: string | null;
}
