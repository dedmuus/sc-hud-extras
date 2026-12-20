//! What the player is doing, worked out from one telemetry frame.

use sc_telemetry_proto::v1::{
    ActorCrewRole, ActorLocomotionState, ActorOperatorMode, GameState, TelemetryStreamResponse,
};
use serde::Serialize;

/// The situation the overlay adapts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Context {
    /// No connection to the game, or no frame yet.
    Offline,
    /// Main menu, or in game with no character.
    Menu,
    /// Loading screen.
    Loading,
    /// The in-game pause menu is open.
    Paused,
    /// Walking around.
    OnFoot,
    /// Floating in space.
    Eva,
    /// In the pilot seat.
    Pilot,
    /// In a crew seat.
    Crew,
    /// In a turret or gunner seat.
    Turret,
    /// Seated, role unknown.
    Seated,
}

impl Context {
    /// Whether the overlay should fade out: menus, loading screens, pause, no connection.
    #[must_use]
    pub fn hides_overlay(self) -> bool {
        matches!(
            self,
            Self::Offline | Self::Menu | Self::Loading | Self::Paused
        )
    }
}

/// The seat's operator mode, when it is doing something specific.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatorMode {
    Flight,
    Combat,
    Turret,
    Missile,
    Scanning,
    Mining,
    QuantumNavigation,
    Refuel,
    Salvage,
}

impl OperatorMode {
    fn from_proto(mode: ActorOperatorMode) -> Option<Self> {
        Some(match mode {
            ActorOperatorMode::Flight => Self::Flight,
            ActorOperatorMode::Combat => Self::Combat,
            ActorOperatorMode::Turret => Self::Turret,
            ActorOperatorMode::Missile => Self::Missile,
            ActorOperatorMode::Scanning => Self::Scanning,
            ActorOperatorMode::Mining => Self::Mining,
            ActorOperatorMode::QuantumNavigation => Self::QuantumNavigation,
            ActorOperatorMode::Refuel => Self::Refuel,
            ActorOperatorMode::Salvage => Self::Salvage,
            ActorOperatorMode::Unspecified | ActorOperatorMode::Inactive => return None,
        })
    }
}

/// Works out the context and operator mode from a frame. `None` means no frame: offline.
#[must_use]
pub fn derive(frame: Option<&TelemetryStreamResponse>) -> (Context, Option<OperatorMode>) {
    let Some(frame) = frame else {
        return (Context::Offline, None);
    };
    if let Some(game) = &frame.game {
        match game.state() {
            GameState::FrontEnd => return (Context::Menu, None),
            GameState::Loading => return (Context::Loading, None),
            GameState::InGame | GameState::Unspecified => {}
        }
        if game.menu_open {
            return (Context::Paused, None);
        }
    }
    let Some(state) = frame.actor.as_ref().and_then(|actor| actor.state.as_ref()) else {
        return (Context::Menu, None);
    };
    let mode = state
        .operator_mode
        .and_then(|_| OperatorMode::from_proto(state.operator_mode()));
    let context = match state.locomotion() {
        ActorLocomotionState::OnFoot => Context::OnFoot,
        ActorLocomotionState::Eva => Context::Eva,
        ActorLocomotionState::Seated => {
            if mode == Some(OperatorMode::Turret) {
                Context::Turret
            } else {
                match state.crew_role() {
                    ActorCrewRole::Pilot => Context::Pilot,
                    ActorCrewRole::Gunner => Context::Turret,
                    ActorCrewRole::Crew => Context::Crew,
                    ActorCrewRole::Unspecified => Context::Seated,
                }
            }
        }
        ActorLocomotionState::Unspecified => Context::Menu,
    };
    let mode = if matches!(
        context,
        Context::Pilot | Context::Crew | Context::Turret | Context::Seated
    ) {
        mode
    } else {
        None
    };
    (context, mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_telemetry_proto::v1::{ActorFrame, ActorState, GameFrame};

    fn frame(game: Option<GameFrame>, state: Option<ActorState>) -> TelemetryStreamResponse {
        TelemetryStreamResponse {
            game,
            actor: state.map(|state| ActorFrame {
                state: Some(state),
                ..ActorFrame::default()
            }),
            ..TelemetryStreamResponse::default()
        }
    }

    fn in_game(menu_open: bool) -> Option<GameFrame> {
        Some(GameFrame {
            state: GameState::InGame as i32,
            menu_open,
            ..GameFrame::default()
        })
    }

    fn seated(role: ActorCrewRole, mode: Option<ActorOperatorMode>) -> ActorState {
        ActorState {
            locomotion: ActorLocomotionState::Seated as i32,
            crew_role: role as i32,
            operator_mode: mode.map(|m| m as i32),
            ..ActorState::default()
        }
    }

    #[test]
    fn no_frame_is_offline() {
        assert_eq!(derive(None), (Context::Offline, None));
    }

    #[test]
    fn menus_loading_and_pause_hide_the_overlay() {
        let menu = frame(
            Some(GameFrame {
                state: GameState::FrontEnd as i32,
                ..GameFrame::default()
            }),
            None,
        );
        let loading = frame(
            Some(GameFrame {
                state: GameState::Loading as i32,
                ..GameFrame::default()
            }),
            None,
        );
        let paused = frame(in_game(true), Some(seated(ActorCrewRole::Pilot, None)));
        for (f, want) in [
            (menu, Context::Menu),
            (loading, Context::Loading),
            (paused, Context::Paused),
        ] {
            let (got, _) = derive(Some(&f));
            assert_eq!(got, want);
            assert!(got.hides_overlay());
        }
    }

    #[test]
    fn seats_map_to_pilot_crew_and_turret() {
        let pilot = frame(
            in_game(false),
            Some(seated(
                ActorCrewRole::Pilot,
                Some(ActorOperatorMode::QuantumNavigation),
            )),
        );
        assert_eq!(
            derive(Some(&pilot)),
            (Context::Pilot, Some(OperatorMode::QuantumNavigation))
        );
        let crew = frame(in_game(false), Some(seated(ActorCrewRole::Crew, None)));
        assert_eq!(derive(Some(&crew)).0, Context::Crew);
        let turret = frame(
            in_game(false),
            Some(seated(
                ActorCrewRole::Crew,
                Some(ActorOperatorMode::Turret),
            )),
        );
        assert_eq!(derive(Some(&turret)).0, Context::Turret);
        let inactive = frame(
            in_game(false),
            Some(seated(
                ActorCrewRole::Pilot,
                Some(ActorOperatorMode::Inactive),
            )),
        );
        assert_eq!(derive(Some(&inactive)), (Context::Pilot, None));
    }

    #[test]
    fn on_foot_and_eva_have_no_operator_mode() {
        let walk = frame(
            in_game(false),
            Some(ActorState {
                locomotion: ActorLocomotionState::OnFoot as i32,
                operator_mode: Some(ActorOperatorMode::Flight as i32),
                ..ActorState::default()
            }),
        );
        assert_eq!(derive(Some(&walk)), (Context::OnFoot, None));
        let eva = frame(
            None,
            Some(ActorState {
                locomotion: ActorLocomotionState::Eva as i32,
                ..ActorState::default()
            }),
        );
        assert_eq!(derive(Some(&eva)).0, Context::Eva);
    }
}
