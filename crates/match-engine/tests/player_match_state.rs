mod domain {
    pub mod event {
        include!("../src/domain/event.rs");
    }
    pub mod model {
        include!("../src/domain/model.rs");
    }
    pub mod player_state {
        include!("../src/domain/player_state.rs");
    }
}

use domain::event::Coordinates;
use domain::model::{Player, PlayerAttributes, PlayerId, PlayerPosition};
use domain::player_state::{
    MovementDirection, PlayerActionState, PlayerMatchState, PlayerMatchStatus, PlayerStateError,
};

fn coordinates(x_meters: f32, y_meters: f32) -> Coordinates {
    Coordinates { x_meters, y_meters }
}

fn sample_player(condition: u8) -> Player {
    Player {
        id: PlayerId(7),
        name: "Sample Player".to_owned(),
        shirt_number: 7,
        position: PlayerPosition::CentralMidfielder,
        attributes: PlayerAttributes::default(),
        condition,
    }
}

#[test]
fn creates_state_from_existing_player() {
    let state = PlayerMatchState::from_player(&sample_player(86), coordinates(52.0, 34.0)).unwrap();

    assert_eq!(state.player_id(), PlayerId(7));
    assert_eq!(state.position(), coordinates(52.0, 34.0));
    assert_eq!(state.condition(), 86);
    assert_eq!(state.status(), PlayerMatchStatus::OnPitch);
    assert_eq!(state.action(), PlayerActionState::Idle);
    assert_eq!(state.movement_direction(), MovementDirection::STATIONARY);
    assert_eq!(state.yellow_cards(), 0);
    assert!(state.validate().is_ok());
}

#[test]
fn accepts_pitch_boundaries_and_rejects_positions_outside_them() {
    assert!(PlayerMatchState::new(PlayerId(1), coordinates(0.0, 0.0), 100).is_ok());
    assert!(PlayerMatchState::new(PlayerId(1), coordinates(105.0, 68.0), 100).is_ok());
    assert_eq!(
        PlayerMatchState::new(PlayerId(1), coordinates(105.01, 34.0), 100).unwrap_err(),
        PlayerStateError::PositionOutsidePitch
    );
    assert_eq!(
        PlayerMatchState::new(PlayerId(1), coordinates(f32::NAN, 34.0), 100).unwrap_err(),
        PlayerStateError::PositionOutsidePitch
    );
}

#[test]
fn updates_position_and_direction_only_with_valid_values() {
    let mut state = PlayerMatchState::new(PlayerId(1), coordinates(10.0, 10.0), 100).unwrap();
    state.update_position(coordinates(25.0, 30.0)).unwrap();
    state
        .set_movement_direction(MovementDirection::new(0.5, -1.0).unwrap())
        .unwrap();
    assert_eq!(state.position(), coordinates(25.0, 30.0));
    assert_eq!(state.movement_direction(), MovementDirection { x: 0.5, y: -1.0 });

    assert_eq!(
        state.update_position(coordinates(-0.1, 30.0)).unwrap_err(),
        PlayerStateError::PositionOutsidePitch
    );
    assert_eq!(state.position(), coordinates(25.0, 30.0));
    assert_eq!(
        MovementDirection::new(1.01, 0.0).unwrap_err(),
        PlayerStateError::InvalidMovementDirection
    );
    assert_eq!(
        MovementDirection::new(f32::NAN, 0.0).unwrap_err(),
        PlayerStateError::InvalidMovementDirection
    );
}

#[test]
fn supports_actions_while_on_pitch() {
    let mut state = PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 100).unwrap();
    state.set_action(PlayerActionState::Moving).unwrap();
    state.set_action(PlayerActionState::Passing).unwrap();
    state.set_action(PlayerActionState::Carrying).unwrap();
    state.set_action(PlayerActionState::Shooting).unwrap();
    state.set_action(PlayerActionState::Defending).unwrap();
    state.set_action(PlayerActionState::Idle).unwrap();
    assert_eq!(state.action(), PlayerActionState::Idle);
}

#[test]
fn substitution_clears_action_and_prevents_reentry_or_further_actions() {
    let mut state = PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 100).unwrap();
    state.set_action(PlayerActionState::Moving).unwrap();
    state
        .set_movement_direction(MovementDirection::new(1.0, 0.0).unwrap())
        .unwrap();
    state.set_status(PlayerMatchStatus::Substituted).unwrap();

    assert!(!state.is_on_pitch());
    assert_eq!(state.action(), PlayerActionState::Idle);
    assert_eq!(state.movement_direction(), MovementDirection::STATIONARY);
    assert_eq!(
        state.set_action(PlayerActionState::Moving).unwrap_err(),
        PlayerStateError::PlayerNotOnPitch
    );
    assert_eq!(
        state.set_status(PlayerMatchStatus::OnPitch).unwrap_err(),
        PlayerStateError::InvalidStatusTransition {
            from: PlayerMatchStatus::Substituted,
            to: PlayerMatchStatus::OnPitch,
        }
    );
}

#[test]
fn unavailable_player_can_return_but_sent_off_player_cannot() {
    let mut unavailable = PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 100).unwrap();
    unavailable.set_status(PlayerMatchStatus::Unavailable).unwrap();
    unavailable.set_status(PlayerMatchStatus::OnPitch).unwrap();
    assert!(unavailable.is_on_pitch());

    unavailable.set_status(PlayerMatchStatus::SentOff).unwrap();
    assert_eq!(
        unavailable.set_status(PlayerMatchStatus::OnPitch).unwrap_err(),
        PlayerStateError::InvalidStatusTransition {
            from: PlayerMatchStatus::SentOff,
            to: PlayerMatchStatus::OnPitch,
        }
    );
}

#[test]
fn condition_must_remain_within_zero_and_one_hundred() {
    assert_eq!(
        PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 101).unwrap_err(),
        PlayerStateError::InvalidCondition(101)
    );
    let mut state = PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 80).unwrap();
    state.set_condition(0).unwrap();
    assert_eq!(state.condition(), 0);
    assert_eq!(
        state.set_condition(101).unwrap_err(),
        PlayerStateError::InvalidCondition(101)
    );
    assert_eq!(state.condition(), 0);
}

#[test]
fn second_yellow_card_sends_player_off() {
    let mut state = PlayerMatchState::new(PlayerId(1), coordinates(50.0, 34.0), 100).unwrap();
    state.record_yellow_card().unwrap();
    assert_eq!(state.yellow_cards(), 1);
    assert!(state.is_on_pitch());

    state.set_action(PlayerActionState::Defending).unwrap();
    state.record_yellow_card().unwrap();
    assert_eq!(state.yellow_cards(), 2);
    assert_eq!(state.status(), PlayerMatchStatus::SentOff);
    assert_eq!(state.action(), PlayerActionState::Idle);
}

#[test]
fn every_gameplay_update_is_rejected_after_player_leaves_the_pitch() {
    for status in [
        PlayerMatchStatus::Substituted,
        PlayerMatchStatus::SentOff,
        PlayerMatchStatus::Unavailable,
    ] {
        let mut state = PlayerMatchState::new(PlayerId(2), coordinates(40.0, 20.0), 75).unwrap();
        state.set_status(status).unwrap();
        let before = state.clone();

        assert_eq!(
            state.update_position(coordinates(41.0, 21.0)),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
        assert_eq!(state, before, "position update mutated state for {status:?}");
        assert_eq!(
            state.set_movement_direction(MovementDirection::new(1.0, 0.0).unwrap()),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
        assert_eq!(state, before, "movement update mutated state for {status:?}");
        assert_eq!(
            state.set_action(PlayerActionState::Moving),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
        assert_eq!(state, before, "action update mutated state for {status:?}");
        assert_eq!(
            state.set_condition(50),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
        assert_eq!(state, before, "condition update mutated state for {status:?}");
        assert_eq!(
            state.record_yellow_card(),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
        assert_eq!(state, before, "card update mutated state for {status:?}");
    }
}

#[test]
fn failed_mutations_are_atomic() {
    let mut state = PlayerMatchState::new(PlayerId(3), coordinates(40.0, 20.0), 80).unwrap();
    state.set_action(PlayerActionState::Carrying).unwrap();
    state
        .set_movement_direction(MovementDirection::new(0.25, -0.5).unwrap())
        .unwrap();
    let before = state.clone();

    assert_eq!(
        state.update_position(coordinates(106.0, 20.0)),
        Err(PlayerStateError::PositionOutsidePitch)
    );
    assert_eq!(state, before);
    assert_eq!(
        state.set_movement_direction(MovementDirection {
            x: f32::INFINITY,
            y: 0.0,
        }),
        Err(PlayerStateError::InvalidMovementDirection)
    );
    assert_eq!(state, before);
    assert_eq!(
        state.set_condition(101),
        Err(PlayerStateError::InvalidCondition(101))
    );
    assert_eq!(state, before);
    state.set_status(PlayerMatchStatus::Substituted).unwrap();
    let after_substitution = state.clone();
    assert_eq!(
        state.set_status(PlayerMatchStatus::OnPitch),
        Err(PlayerStateError::InvalidStatusTransition {
            from: PlayerMatchStatus::Substituted,
            to: PlayerMatchStatus::OnPitch,
        })
    );
    assert_eq!(state, after_substitution);
}

#[test]
fn second_yellow_clears_both_action_and_movement_and_blocks_further_updates() {
    let mut state = PlayerMatchState::new(PlayerId(4), coordinates(50.0, 34.0), 90).unwrap();
    state.set_action(PlayerActionState::Defending).unwrap();
    state
        .set_movement_direction(MovementDirection::new(-1.0, 0.5).unwrap())
        .unwrap();
    state.record_yellow_card().unwrap();
    state.record_yellow_card().unwrap();

    assert_eq!(state.status(), PlayerMatchStatus::SentOff);
    assert_eq!(state.action(), PlayerActionState::Idle);
    assert_eq!(state.movement_direction(), MovementDirection::STATIONARY);
    assert!(state.validate().is_ok());
    assert_eq!(
        state.set_condition(10),
        Err(PlayerStateError::PlayerNotOnPitch)
    );
}
