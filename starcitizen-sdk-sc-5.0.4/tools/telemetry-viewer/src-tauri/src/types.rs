// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

use serde::Serialize;

use sc_telemetry_client::TrackedContract;

use crate::catalog::JsFieldReadings;
use crate::proto;

#[derive(Serialize, Clone, Default)]
pub struct JsTriggerableAction {
    pub action_name: String,
    pub category: String,
    pub holdable: bool,
}

impl From<proto::TriggerableAction> for JsTriggerableAction {
    fn from(v: proto::TriggerableAction) -> Self {
        Self {
            action_name: v.action_name,
            category: v.category,
            holdable: v.holdable,
        }
    }
}

fn trigger_status_to_string(value: i32) -> String {
    use proto::TriggerGameActionStatus;
    match TriggerGameActionStatus::try_from(value).unwrap_or(TriggerGameActionStatus::Unspecified) {
        TriggerGameActionStatus::Unspecified => "unspecified".to_string(),
        TriggerGameActionStatus::Ok => "ok".to_string(),
        TriggerGameActionStatus::UnknownAction => "unknown_action".to_string(),
        TriggerGameActionStatus::MapInactive => "map_inactive".to_string(),
        TriggerGameActionStatus::RateLimited => "rate_limited".to_string(),
        TriggerGameActionStatus::Failed => "failed".to_string(),
        TriggerGameActionStatus::HoldNotAllowed => "hold_not_allowed".to_string(),
        TriggerGameActionStatus::Filtered => "filtered".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsTriggerResult {
    pub status: String,
    pub message: String,
}

impl From<proto::TriggerGameActionResponse> for JsTriggerResult {
    fn from(v: proto::TriggerGameActionResponse) -> Self {
        Self {
            status: trigger_status_to_string(v.status),
            message: v.message,
        }
    }
}

/// A failed unary RPC, as the UI shows it.
#[derive(Serialize, Clone)]
pub struct JsRpcError {
    pub rpc: String,
    /// gRPC code name, or "Local" for a call that never reached the wire.
    pub code: String,
    pub code_num: i32,
    pub message: String,
    /// Transport cause chain that tonic wraps inside the status.
    pub detail: Option<String>,
}

impl JsRpcError {
    pub fn from_status(rpc: &str, status: &tonic::Status) -> Self {
        Self {
            rpc: rpc.to_string(),
            code: format!("{:?}", status.code()),
            code_num: status.code() as i32,
            message: status.message().to_string(),
            detail: source_chain(status),
        }
    }

    pub fn from_client_error(rpc: &str, error: &sc_telemetry_client::ClientError) -> Self {
        use sc_telemetry_client::ClientError;
        match error {
            ClientError::Rpc(status) => Self::from_status(rpc, status),
            ClientError::Unauthenticated => Self {
                rpc: rpc.to_string(),
                code: format!("{:?}", tonic::Code::Unauthenticated),
                code_num: tonic::Code::Unauthenticated as i32,
                message: error.to_string(),
                detail: None,
            },
            other => Self {
                rpc: rpc.to_string(),
                code: format!("{:?}", tonic::Code::Unknown),
                code_num: tonic::Code::Unknown as i32,
                message: other.to_string(),
                detail: source_chain(other),
            },
        }
    }

    /// Builds an error for a call that never reached the wire, such as one with no connection.
    pub fn local(rpc: &str, message: impl Into<String>) -> Self {
        Self {
            rpc: rpc.to_string(),
            code: "Local".to_string(),
            code_num: -1,
            message: message.into(),
            detail: None,
        }
    }

    pub fn to_log_line(&self) -> String {
        let mut s = format!("{} failed: {} — {}", self.rpc, self.code, self.message);
        if let Some(d) = &self.detail {
            s.push_str(&format!(" (cause: {})", d));
        }
        s
    }
}

// Transport failures arrive as `Code::Unknown`, with the real reason only in the source chain.
fn source_chain(err: &dyn std::error::Error) -> Option<String> {
    let mut parts = Vec::new();
    let mut cur = err.source();
    while let Some(e) = cur {
        parts.push(e.to_string());
        cur = e.source();
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" -> "))
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsAvailability {
    pub enabled: bool,
    pub active: bool,
}

impl From<proto::Availability> for JsAvailability {
    fn from(v: proto::Availability) -> Self {
        Self {
            enabled: v.enabled,
            active: v.active,
        }
    }
}

fn availability_or_default(v: Option<proto::Availability>) -> JsAvailability {
    v.map(Into::into).unwrap_or_default()
}

#[derive(Serialize, Clone, Default)]
pub struct JsGauge {
    pub current: f32,
    pub max: f32,
}

impl From<proto::Gauge> for JsGauge {
    fn from(v: proto::Gauge) -> Self {
        Self {
            current: v.current,
            max: v.max,
        }
    }
}

fn gauge_or_default(v: Option<proto::Gauge>) -> JsGauge {
    v.map(Into::into).unwrap_or_default()
}

#[derive(Serialize, Clone, Default)]
pub struct JsAxisFeedback {
    pub resistance: f32,
    pub damping: f32,
}

impl From<proto::AxisFeedback> for JsAxisFeedback {
    fn from(v: proto::AxisFeedback) -> Self {
        Self {
            resistance: v.resistance,
            damping: v.damping,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsFeedbackAxes {
    pub x: JsAxisFeedback,
    pub y: JsAxisFeedback,
    pub z: JsAxisFeedback,
}

impl From<proto::FeedbackAxes> for JsFeedbackAxes {
    fn from(v: proto::FeedbackAxes) -> Self {
        Self {
            x: v.x.map(Into::into).unwrap_or_default(),
            y: v.y.map(Into::into).unwrap_or_default(),
            z: v.z.map(Into::into).unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsForceFeedbackFrame {
    pub angular: JsFeedbackAxes,
    pub linear: JsFeedbackAxes,
    pub gunfire: f32,
    pub stick_shaker: f32,
}

impl From<proto::ForceFeedbackFrame> for JsForceFeedbackFrame {
    fn from(v: proto::ForceFeedbackFrame) -> Self {
        Self {
            angular: v.angular.map(Into::into).unwrap_or_default(),
            linear: v.linear.map(Into::into).unwrap_or_default(),
            gunfire: v.gunfire,
            stick_shaker: v.stick_shaker,
        }
    }
}

fn actor_locomotion_state_to_string(value: i32) -> String {
    use proto::ActorLocomotionState;
    match ActorLocomotionState::try_from(value).unwrap_or(ActorLocomotionState::Unspecified) {
        ActorLocomotionState::Unspecified => "unspecified".to_string(),
        ActorLocomotionState::OnFoot => "on_foot".to_string(),
        ActorLocomotionState::Eva => "eva".to_string(),
        ActorLocomotionState::Seated => "seated".to_string(),
    }
}

fn actor_crew_role_to_string(value: i32) -> String {
    use proto::ActorCrewRole;
    match ActorCrewRole::try_from(value).unwrap_or(ActorCrewRole::Unspecified) {
        ActorCrewRole::Unspecified => "unspecified".to_string(),
        ActorCrewRole::Pilot => "pilot".to_string(),
        ActorCrewRole::Gunner => "gunner".to_string(),
        ActorCrewRole::Crew => "crew".to_string(),
    }
}

fn actor_operator_mode_to_string(value: i32) -> String {
    use proto::ActorOperatorMode;
    match ActorOperatorMode::try_from(value).unwrap_or(ActorOperatorMode::Unspecified) {
        ActorOperatorMode::Unspecified => "unspecified".to_string(),
        ActorOperatorMode::Inactive => "inactive".to_string(),
        ActorOperatorMode::Flight => "flight".to_string(),
        ActorOperatorMode::Combat => "combat".to_string(),
        ActorOperatorMode::Turret => "turret".to_string(),
        ActorOperatorMode::Missile => "missile".to_string(),
        ActorOperatorMode::Scanning => "scanning".to_string(),
        ActorOperatorMode::Mining => "mining".to_string(),
        ActorOperatorMode::QuantumNavigation => "quantum_navigation".to_string(),
        ActorOperatorMode::Refuel => "refuel".to_string(),
        ActorOperatorMode::Salvage => "salvage".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsActorVitals {
    pub health: JsGauge,
    pub oxygen: JsGauge,
    pub hunger: JsGauge,
    pub thirst: JsGauge,
    pub body_temperature: JsGauge,
    pub heart_rate: f32,
    pub gravity: f32,
    pub pressure: f32,
    pub intoxication_level: i32,
}

impl From<proto::ActorVitals> for JsActorVitals {
    fn from(v: proto::ActorVitals) -> Self {
        Self {
            health: gauge_or_default(v.health),
            oxygen: gauge_or_default(v.oxygen),
            hunger: gauge_or_default(v.hunger),
            thirst: gauge_or_default(v.thirst),
            body_temperature: gauge_or_default(v.body_temperature),
            heart_rate: v.heart_rate,
            gravity: v.gravity,
            pressure: v.pressure,
            intoxication_level: v.intoxication_level,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsActorEnvironment {
    pub external_temperature: f32,
    pub ambient_radiation_rate: f32,
    pub breathable_atmosphere: bool,
}

impl From<proto::ActorEnvironment> for JsActorEnvironment {
    fn from(v: proto::ActorEnvironment) -> Self {
        Self {
            external_temperature: v.external_temperature,
            ambient_radiation_rate: v.ambient_radiation_rate,
            breathable_atmosphere: v.breathable_atmosphere,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsLocationName {
    pub id: String,
    pub display_name: String,
}

impl From<proto::LocationName> for JsLocationName {
    fn from(v: proto::LocationName) -> Self {
        Self {
            id: v.id,
            display_name: v.display_name,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsActorLocation {
    /// Outermost first. Empty while unknown.
    pub hierarchy: Vec<JsLocationName>,
    pub jurisdiction: Option<JsLocationName>,
    pub armistice_zone: bool,
}

impl From<proto::ActorLocation> for JsActorLocation {
    fn from(v: proto::ActorLocation) -> Self {
        Self {
            hierarchy: v.hierarchy.into_iter().map(Into::into).collect(),
            jurisdiction: v.jurisdiction.map(Into::into),
            armistice_zone: v.armistice_zone,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsContractDetails {
    pub contract_id: String,
    pub title: String,
    pub giver_name: String,
    pub current_objective: Option<String>,
    pub objectives_completed: u32,
    pub objectives_total: u32,
    pub ends_at_unix_ms: Option<i64>,
}

impl From<proto::ContractDetails> for JsContractDetails {
    fn from(v: proto::ContractDetails) -> Self {
        Self {
            contract_id: v.contract_id,
            title: v.title,
            giver_name: v.giver_name,
            current_objective: v.current_objective.map(|o| o.text),
            objectives_completed: v.objectives_completed,
            objectives_total: v.objectives_total,
            ends_at_unix_ms: v.ends_at_unix_ms,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsTrackedContract {
    pub revision: u32,
    /// The last details received. They belong to an older revision while `pending` is true.
    pub details: Option<JsContractDetails>,
    pub pending: bool,
}

impl From<&TrackedContract> for JsTrackedContract {
    fn from(v: &TrackedContract) -> Self {
        Self {
            revision: v.revision,
            details: v.details.as_deref().cloned().map(Into::into),
            pending: v.pending(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsActorState {
    pub locomotion: String,
    pub crew_role: String,
    pub seat_name: String,
    pub uec_balance: i64,
    pub operator_mode: Option<String>,
    pub location: Option<JsActorLocation>,
    /// Filled from a `ContractLatch`, because a single frame doesn't carry the details.
    pub tracked_contract: Option<JsTrackedContract>,
    pub crime_stat: u32,
    pub player_name: String,
}

impl From<proto::ActorState> for JsActorState {
    fn from(v: proto::ActorState) -> Self {
        Self {
            locomotion: actor_locomotion_state_to_string(v.locomotion),
            crew_role: actor_crew_role_to_string(v.crew_role),
            seat_name: v.seat_name,
            uec_balance: v.uec_balance,
            operator_mode: v.operator_mode.map(actor_operator_mode_to_string),
            location: v.location.map(Into::into),
            tracked_contract: None,
            crime_stat: v.crime_stat,
            player_name: v.player_name,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsActorFrame {
    pub vitals: JsActorVitals,
    pub state: JsActorState,
    pub environment: JsActorEnvironment,
}

impl From<proto::ActorFrame> for JsActorFrame {
    fn from(v: proto::ActorFrame) -> Self {
        Self {
            vitals: v.vitals.map(Into::into).unwrap_or_default(),
            state: v.state.map(Into::into).unwrap_or_default(),
            environment: v.environment.map(Into::into).unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleDoorState {
    pub open_state: String,
    pub lock_state: String,
}

fn door_open_state_to_string(value: i32) -> String {
    use proto::vehicle_door_state::DoorOpenState;
    match DoorOpenState::try_from(value).unwrap_or(DoorOpenState::Unspecified) {
        DoorOpenState::Unspecified => "unspecified".to_string(),
        DoorOpenState::Opened => "opened".to_string(),
        DoorOpenState::Closed => "closed".to_string(),
    }
}

fn door_lock_state_to_string(value: i32) -> String {
    use proto::vehicle_door_state::DoorLockState;
    match DoorLockState::try_from(value).unwrap_or(DoorLockState::Unspecified) {
        DoorLockState::Unspecified => "unspecified".to_string(),
        DoorLockState::Unlocked => "unlocked".to_string(),
        DoorLockState::Locked => "locked".to_string(),
    }
}

impl From<proto::VehicleDoorState> for JsVehicleDoorState {
    fn from(v: proto::VehicleDoorState) -> Self {
        Self {
            open_state: door_open_state_to_string(v.open_state),
            lock_state: door_lock_state_to_string(v.lock_state),
        }
    }
}

fn annunciator_state_to_string(value: i32) -> String {
    use proto::vehicle_annunciator::AnnunciatorState;
    match AnnunciatorState::try_from(value).unwrap_or(AnnunciatorState::Unspecified) {
        AnnunciatorState::Unspecified => "unspecified".to_string(),
        AnnunciatorState::Nominal => "nominal".to_string(),
        AnnunciatorState::Off => "off".to_string(),
        AnnunciatorState::MinorFlashing => "minor_flashing".to_string(),
        AnnunciatorState::MinorOn => "minor_on".to_string(),
        AnnunciatorState::MajorFlashing => "major_flashing".to_string(),
        AnnunciatorState::MajorOn => "major_on".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleAnnunciator {
    pub pwr: String,
    pub wpn: String,
    pub thr: String,
    pub shld: String,
    pub cool: String,
    pub qdrv: String,
    pub radr: String,
    pub prox: String,
    pub hit: String,
    pub misl: String,
}

impl From<proto::VehicleAnnunciator> for JsVehicleAnnunciator {
    fn from(v: proto::VehicleAnnunciator) -> Self {
        Self {
            pwr: annunciator_state_to_string(v.pwr),
            wpn: annunciator_state_to_string(v.wpn),
            thr: annunciator_state_to_string(v.thr),
            shld: annunciator_state_to_string(v.shld),
            cool: annunciator_state_to_string(v.cool),
            qdrv: annunciator_state_to_string(v.qdrv),
            radr: annunciator_state_to_string(v.radr),
            prox: annunciator_state_to_string(v.prox),
            hit: annunciator_state_to_string(v.hit),
            misl: annunciator_state_to_string(v.misl),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleFlightSettings {
    pub ifcs_coupled: JsAvailability,
    pub ifcs_esp: JsAvailability,
    pub ifcs_gravity_compensation: JsAvailability,
    pub ifcs_g_safe: JsAvailability,
    pub ifcs_cruise_mode: JsAvailability,
    pub ifcs_spacebreak_enables_boost: bool,
    pub ifcs_speed_limiter: JsAvailability,
    pub ifcs_proximity_assist: JsAvailability,
    pub ifcs_proximity_assist_landing: JsAvailability,
    pub ifcs_stability: JsAvailability,
    pub ifcs_core: JsAvailability,
    pub advanced_hud_enabled_scm: bool,
    pub advanced_hud_enabled_nav: bool,
    pub advanced_hud_labels: bool,
    pub course_prediction: bool,
    pub ifcs_wind_compensation: JsAvailability,
    pub ifcs_g_safe_disabled_by_boost: bool,
    pub ifcs_command_behaviour: JsAvailability,
    pub flight_light_amplification: bool,
}

impl From<proto::VehicleFlightSettings> for JsVehicleFlightSettings {
    fn from(v: proto::VehicleFlightSettings) -> Self {
        Self {
            ifcs_coupled: availability_or_default(v.ifcs_coupled),
            ifcs_esp: availability_or_default(v.ifcs_esp),
            ifcs_gravity_compensation: availability_or_default(v.ifcs_gravity_compensation),
            ifcs_g_safe: availability_or_default(v.ifcs_g_safe),
            ifcs_cruise_mode: availability_or_default(v.ifcs_cruise_mode),
            ifcs_spacebreak_enables_boost: v.ifcs_spacebreak_enables_boost,
            ifcs_speed_limiter: availability_or_default(v.ifcs_speed_limiter),
            ifcs_proximity_assist: availability_or_default(v.ifcs_proximity_assist),
            ifcs_proximity_assist_landing: availability_or_default(v.ifcs_proximity_assist_landing),
            ifcs_stability: availability_or_default(v.ifcs_stability),
            ifcs_core: availability_or_default(v.ifcs_core),
            advanced_hud_enabled_scm: v.advanced_hud_enabled_scm,
            advanced_hud_enabled_nav: v.advanced_hud_enabled_nav,
            advanced_hud_labels: v.advanced_hud_labels,
            course_prediction: v.course_prediction,
            ifcs_wind_compensation: availability_or_default(v.ifcs_wind_compensation),
            ifcs_g_safe_disabled_by_boost: v.ifcs_g_safe_disabled_by_boost,
            ifcs_command_behaviour: availability_or_default(v.ifcs_command_behaviour),
            flight_light_amplification: v.flight_light_amplification,
        }
    }
}

fn deployment_state_to_string(value: i32) -> String {
    use proto::VehicleComponentDeploymentState;
    match VehicleComponentDeploymentState::try_from(value)
        .unwrap_or(VehicleComponentDeploymentState::Unspecified)
    {
        VehicleComponentDeploymentState::Unspecified => "unspecified".to_string(),
        VehicleComponentDeploymentState::Retracted => "retracted".to_string(),
        VehicleComponentDeploymentState::Deploying => "deploying".to_string(),
        VehicleComponentDeploymentState::Deployed => "deployed".to_string(),
        VehicleComponentDeploymentState::Retracting => "retracting".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleFlightState {
    pub is_landed: bool,
    pub gear: Option<String>,
    pub vtol: Option<String>,
    pub transformation: Option<String>,
}

impl From<proto::VehicleFlightState> for JsVehicleFlightState {
    fn from(v: proto::VehicleFlightState) -> Self {
        Self {
            is_landed: v.is_landed,
            gear: v.gear.map(deployment_state_to_string),
            vtol: v.vtol.map(deployment_state_to_string),
            transformation: v.transformation.map(deployment_state_to_string),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleThrusterBoost {
    pub engaged: bool,
    pub output: f32,
    pub reserves: f32,
    pub critical: bool,
}

impl From<proto::VehicleThrusterBoost> for JsVehicleThrusterBoost {
    fn from(v: proto::VehicleThrusterBoost) -> Self {
        Self {
            engaged: v.engaged,
            output: v.output,
            reserves: v.reserves,
            critical: v.critical,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleFlightInstruments {
    pub speed: f32,
    pub hydrogen_fuel: f32,
    /// None when the vehicle has no quantum fuel capacity.
    pub quantum_fuel: Option<f32>,
    pub g_meter: Option<JsGauge>,
    pub boost: JsVehicleThrusterBoost,
    pub altitude: Option<f32>,
    pub radar_altitude: f32,
    pub vertical_speed_indicator: f32,
    pub atmospheric_density: f32,
    pub heading: f32,
}

impl From<proto::VehicleFlightInstruments> for JsVehicleFlightInstruments {
    fn from(v: proto::VehicleFlightInstruments) -> Self {
        Self {
            speed: v.speed,
            hydrogen_fuel: v.hydrogen_fuel,
            quantum_fuel: v.quantum_fuel,
            g_meter: v.g_meter.map(Into::into),
            boost: v.boost.map(Into::into).unwrap_or_default(),
            altitude: v.altitude,
            radar_altitude: v.radar_altitude,
            vertical_speed_indicator: v.vertical_speed_indicator,
            atmospheric_density: v.atmospheric_density,
            heading: v.heading,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleFlight {
    pub state: JsVehicleFlightState,
    pub settings: JsVehicleFlightSettings,
    pub instruments: JsVehicleFlightInstruments,
}

impl From<proto::VehicleFlight> for JsVehicleFlight {
    fn from(v: proto::VehicleFlight) -> Self {
        Self {
            state: v.state.map(Into::into).unwrap_or_default(),
            settings: v.settings.map(Into::into).unwrap_or_default(),
            instruments: v.instruments.map(Into::into).unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehiclePowerState {
    pub powerplants: bool,
    pub engines: bool,
    pub weapons: bool,
    pub coolers: bool,
    pub life_support: bool,
    pub gravity_generators: bool,
    pub sensors: bool,
    pub shield_generators: bool,
    pub shield_emitters: bool,
}

impl From<proto::VehiclePowerState> for JsVehiclePowerState {
    fn from(v: proto::VehiclePowerState) -> Self {
        Self {
            powerplants: v.powerplants,
            engines: v.engines,
            weapons: v.weapons,
            coolers: v.coolers,
            life_support: v.life_support,
            gravity_generators: v.gravity_generators,
            sensors: v.sensors,
            shield_generators: v.shield_generators,
            shield_emitters: v.shield_emitters,
        }
    }
}

fn vehicle_type_to_string(value: i32) -> String {
    use proto::VehicleType;
    match VehicleType::try_from(value).unwrap_or(VehicleType::Unspecified) {
        VehicleType::Unspecified => "unspecified".to_string(),
        VehicleType::Spaceship => "spaceship".to_string(),
        VehicleType::Ground => "ground".to_string(),
        VehicleType::Gravlev => "gravlev".to_string(),
        VehicleType::Boat => "boat".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleShields {
    pub level: f32,
    pub faces: Vec<f32>,
}

impl From<proto::VehicleShields> for JsVehicleShields {
    fn from(v: proto::VehicleShields) -> Self {
        Self {
            level: v.level,
            faces: v.faces,
        }
    }
}

// The game reports master modes missing from the enum, such as SMP, as "unspecified".
fn vehicle_master_mode_to_string(value: i32) -> String {
    use proto::VehicleMasterMode;
    match VehicleMasterMode::try_from(value).unwrap_or(VehicleMasterMode::Unspecified) {
        VehicleMasterMode::Unspecified => "unspecified".to_string(),
        VehicleMasterMode::Navigation => "navigation".to_string(),
        VehicleMasterMode::Scm => "scm".to_string(),
        VehicleMasterMode::Stealth => "stealth".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleMasterModeState {
    pub mode: String,
    pub spooled: bool,
}

impl From<proto::VehicleMasterModeState> for JsVehicleMasterModeState {
    fn from(v: proto::VehicleMasterModeState) -> Self {
        Self {
            mode: vehicle_master_mode_to_string(v.mode),
            spooled: v.spooled,
        }
    }
}

fn quantum_travel_state_to_string(value: i32) -> String {
    use proto::QuantumTravelState;
    match QuantumTravelState::try_from(value).unwrap_or(QuantumTravelState::Unspecified) {
        QuantumTravelState::Unspecified => "unspecified".to_string(),
        QuantumTravelState::Off => "off".to_string(),
        QuantumTravelState::Idle => "idle".to_string(),
        QuantumTravelState::Aligning => "aligning".to_string(),
        QuantumTravelState::Traveling => "traveling".to_string(),
        QuantumTravelState::Cooldown => "cooldown".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleQuantumTravel {
    pub state: String,
    pub spool_ratio: f32,
    pub calibration_ratio: f32,
    pub destination: Option<JsLocationName>,
    pub eta_seconds: Option<f32>,
    pub remaining_distance_m: Option<f64>,
}

impl From<proto::VehicleQuantumTravel> for JsVehicleQuantumTravel {
    fn from(v: proto::VehicleQuantumTravel) -> Self {
        Self {
            state: quantum_travel_state_to_string(v.state),
            spool_ratio: v.spool_ratio,
            calibration_ratio: v.calibration_ratio,
            destination: v.destination.map(Into::into),
            eta_seconds: v.eta_seconds,
            remaining_distance_m: v.remaining_distance_m,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleState {
    pub name: String,
    pub class_name: String,
    pub manufacturer: String,
    pub vehicle_type: String,
    pub lights_enabled: bool,
    pub doors: Option<JsVehicleDoorState>,
    pub annunciators: Option<JsVehicleAnnunciator>,
    pub flight: Option<JsVehicleFlight>,
    pub power: Option<JsVehiclePowerState>,
    pub shields: Option<JsVehicleShields>,
    /// None when the game has no health source for the vehicle.
    pub health: Option<f32>,
    pub master_mode: Option<JsVehicleMasterModeState>,
    pub quantum_travel: Option<JsVehicleQuantumTravel>,
}

impl From<proto::VehicleState> for JsVehicleState {
    fn from(v: proto::VehicleState) -> Self {
        Self {
            name: v.name,
            class_name: v.class_name,
            manufacturer: v.manufacturer,
            vehicle_type: vehicle_type_to_string(v.r#type),
            lights_enabled: v.lights_enabled,
            doors: v.doors.map(Into::into),
            annunciators: v.annunciators.map(Into::into),
            flight: v.flight.map(Into::into),
            power: v.power.map(Into::into),
            shields: v.shields.map(Into::into),
            health: v.health,
            master_mode: v.master_mode.map(Into::into),
            quantum_travel: v.quantum_travel.map(Into::into),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsVehicleFrame {
    pub state: JsVehicleState,
}

impl From<proto::VehicleFrame> for JsVehicleFrame {
    fn from(v: proto::VehicleFrame) -> Self {
        Self {
            state: v.state.map(Into::into).unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsWeaponsSettings {
    pub fallback_convergence_distance: bool,
    pub magnified_ui: bool,
    pub precision_lines: bool,
    pub staggered_fire: bool,
    pub use_lag_pips: bool,
    pub use_single_pips: bool,
    pub use_fading_pips: bool,
    pub gimbals_locked: bool,
}

impl From<proto::WeaponsSettings> for JsWeaponsSettings {
    fn from(v: proto::WeaponsSettings) -> Self {
        Self {
            fallback_convergence_distance: v.fallback_convergence_distance,
            magnified_ui: v.magnified_ui,
            precision_lines: v.precision_lines,
            staggered_fire: v.staggered_fire,
            use_lag_pips: v.use_lag_pips,
            use_single_pips: v.use_single_pips,
            use_fading_pips: v.use_fading_pips,
            gimbals_locked: v.gimbals_locked,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsWeaponState {
    pub name: String,
    pub is_powered: bool,
    pub ready_to_fire: bool,
    pub contained_in_preset: bool,
}

impl From<proto::WeaponState> for JsWeaponState {
    fn from(v: proto::WeaponState) -> Self {
        Self {
            name: v.name,
            is_powered: v.is_powered,
            ready_to_fire: v.ready_to_fire,
            contained_in_preset: v.contained_in_preset,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsCountermeasures {
    pub cm_type: String,
    pub amount: u32,
}

impl From<proto::Countermeasures> for JsCountermeasures {
    fn from(v: proto::Countermeasures) -> Self {
        use proto::countermeasures::CountermeasureType;
        let cm_type = match CountermeasureType::try_from(v.r#type) {
            Ok(CountermeasureType::Decoy) => "Decoy",
            Ok(CountermeasureType::Noise) => "Noise",
            _ => "Unknown",
        };
        Self {
            cm_type: cm_type.to_string(),
            amount: v.amount,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsWeaponsFrame {
    pub settings: JsWeaponsSettings,
    pub preset_index: u32,
    pub preset_name: String,
    pub weapons: Vec<JsWeaponState>,
    pub countermeasures: Vec<JsCountermeasures>,
}

impl From<proto::WeaponsFrame> for JsWeaponsFrame {
    fn from(v: proto::WeaponsFrame) -> Self {
        Self {
            settings: v.settings.map(Into::into).unwrap_or_default(),
            preset_index: v.preset_index,
            preset_name: v.preset_name,
            weapons: v.weapons.into_iter().map(Into::into).collect(),
            countermeasures: v.countermeasures.into_iter().map(Into::into).collect(),
        }
    }
}

fn game_event_type_to_string(value: i32) -> String {
    use proto::game_event::GameEventType;
    match GameEventType::try_from(value).unwrap_or(GameEventType::Unspecified) {
        GameEventType::Unspecified => "unspecified".to_string(),
        GameEventType::ActorSpawn => "actor_spawn".to_string(),
        GameEventType::ActorDead => "actor_dead".to_string(),
        GameEventType::ActorEnterSeat => "actor_enter_seat".to_string(),
        GameEventType::ActorLeaveSeat => "actor_leave_seat".to_string(),
        GameEventType::ActorRespawn => "actor_respawn".to_string(),
        GameEventType::ActorDowned => "actor_downed".to_string(),
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsGameEvent {
    pub event_type: String,
}

impl From<proto::GameEvent> for JsGameEvent {
    fn from(v: proto::GameEvent) -> Self {
        Self {
            event_type: game_event_type_to_string(v.r#type),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsEventsFrame {
    pub events: Vec<JsGameEvent>,
}

impl From<proto::EventsFrame> for JsEventsFrame {
    fn from(v: proto::EventsFrame) -> Self {
        Self {
            events: v.events.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsTurretFrame {
    pub light_amplification: bool,
}

impl From<proto::TurretFrame> for JsTurretFrame {
    fn from(v: proto::TurretFrame) -> Self {
        Self {
            light_amplification: v.light_amplification,
        }
    }
}

fn game_state_to_string(value: i32) -> String {
    use proto::GameState;
    match GameState::try_from(value).unwrap_or(GameState::Unspecified) {
        GameState::Unspecified => "unspecified".to_string(),
        GameState::FrontEnd => "front_end".to_string(),
        GameState::Loading => "loading".to_string(),
        GameState::InGame => "in_game".to_string(),
    }
}

#[derive(Serialize, Clone)]
pub struct JsVideoMemory {
    pub used_mb: u32,
    pub budget_mb: u32,
}

impl From<proto::VideoMemory> for JsVideoMemory {
    fn from(v: proto::VideoMemory) -> Self {
        Self {
            used_mb: v.used_mb,
            budget_mb: v.budget_mb,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct JsNetworkStats {
    pub ping_ms: f32,
    pub packet_loss_percent: f32,
    pub bits_per_second_in: u32,
    pub bits_per_second_out: u32,
}

impl From<proto::NetworkStats> for JsNetworkStats {
    fn from(v: proto::NetworkStats) -> Self {
        Self {
            ping_ms: v.ping_ms,
            packet_loss_percent: v.packet_loss_percent,
            bits_per_second_in: v.bits_per_second_in,
            bits_per_second_out: v.bits_per_second_out,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct JsServerPerformance {
    pub fps: f32,
    pub min_frame_time_ms: f32,
    pub max_frame_time_ms: f32,
    pub hitch_count: u32,
}

impl From<proto::ServerPerformance> for JsServerPerformance {
    fn from(v: proto::ServerPerformance) -> Self {
        Self {
            fps: v.fps,
            min_frame_time_ms: v.min_frame_time_ms,
            max_frame_time_ms: v.max_frame_time_ms,
            hitch_count: v.hitch_count,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct JsGameDebugInfo {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub main_thread_ms: f32,
    pub render_thread_ms: f32,
    pub gpu_ms: Option<f32>,
    pub vram: Option<JsVideoMemory>,
    pub network: Option<JsNetworkStats>,
    pub server: Option<JsServerPerformance>,
    pub universe_time_unix_ms: i64,
    pub shard_id: Option<String>,
    pub shard_name: Option<String>,
}

impl From<proto::GameDebugInfo> for JsGameDebugInfo {
    fn from(v: proto::GameDebugInfo) -> Self {
        Self {
            fps: v.fps,
            frame_time_ms: v.frame_time_ms,
            main_thread_ms: v.main_thread_ms,
            render_thread_ms: v.render_thread_ms,
            gpu_ms: v.gpu_ms,
            vram: v.vram.map(Into::into),
            network: v.network.map(Into::into),
            server: v.server.map(Into::into),
            universe_time_unix_ms: v.universe_time_unix_ms,
            shard_id: v.shard_id,
            shard_name: v.shard_name,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsGameFrame {
    pub state: String,
    pub menu_open: bool,
    pub game_mode: String,
    /// Set only while `server.game.telemetry.debug.displayinfo` is on.
    pub debug: Option<JsGameDebugInfo>,
}

impl From<proto::GameFrame> for JsGameFrame {
    fn from(v: proto::GameFrame) -> Self {
        Self {
            state: game_state_to_string(v.state),
            menu_open: v.menu_open,
            game_mode: v.game_mode,
            debug: v.debug.map(Into::into),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsFrameHeader {
    pub sequence: u64,
    pub game_time_unix_ms: i64,
}

impl From<proto::FrameHeader> for JsFrameHeader {
    fn from(v: proto::FrameHeader) -> Self {
        Self {
            sequence: v.sequence,
            game_time_unix_ms: v.game_time_unix_ms,
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct JsTelemetryFrame {
    pub header: JsFrameHeader,
    /// False when no local player exists, for example in the front end or while loading.
    pub has_actor: bool,
    pub actor: JsActorFrame,
    pub vehicle: JsVehicleFrame,
    pub weapons: JsWeaponsFrame,
    pub events: JsEventsFrame,
    pub force_feedback: JsForceFeedbackFrame,
    pub turret: JsTurretFrame,
    pub game: JsGameFrame,
    /// A reading for each catalog field that has data in this frame, by field id.
    pub fields: JsFieldReadings,
}

impl JsTelemetryFrame {
    /// `tracked` is the contract that a `ContractLatch` keeps after it absorbs this frame.
    pub fn from_response(v: proto::TelemetryStreamResponse, tracked: Option<&TrackedContract>) -> Self {
        let fields = crate::catalog::readings(&v);
        let mut frame = Self {
            fields,
            header: v.header.map(Into::into).unwrap_or_default(),
            has_actor: v.actor.is_some(),
            actor: v.actor.map(Into::into).unwrap_or_default(),
            vehicle: v.vehicle.map(Into::into).unwrap_or_default(),
            weapons: v.weapons.map(Into::into).unwrap_or_default(),
            events: v.events.map(Into::into).unwrap_or_default(),
            force_feedback: v.force_feedback.map(Into::into).unwrap_or_default(),
            turret: v.turret.map(Into::into).unwrap_or_default(),
            game: v.game.map(Into::into).unwrap_or_default(),
        };
        frame.actor.state.tracked_contract = tracked.map(Into::into);
        frame
    }
}
