//! Integration tests for the isolated carry resolver.
//! Domain modules are included directly because action-module registration is
//! intentionally owned by the integration coordinator.
#[path = "../src/domain/event.rs"]
pub mod event;
#[path = "../src/domain/model.rs"]
pub mod model;

mod domain {
    pub use crate::event;
    pub use crate::model;
}

#[path = "../src/simulation/actions/carry.rs"]
mod carry;

use carry::{
    resolve_carry, CarryError, CarryInput, CarryOutcome, CarryStyle, DefenderInput,
};
use event::Coordinates;
use model::{Player, PlayerAttributes, PlayerId, PlayerPosition};

fn player(id: u16, tackling: u8) -> Player {
    let mut attributes = PlayerAttributes::default();
    attributes.dribbling = 18;
    attributes.technique = 17;
    attributes.decisions = 16;
    attributes.pace = 15;
    attributes.acceleration = 15;
    attributes.tackling = tackling;
    Player {
        id: PlayerId(id),
        name: format!("Player {id}"),
        shirt_number: id as u8,
        position: PlayerPosition::CentralMidfielder,
        attributes,
        condition: 90,
    }
}

fn base_input<'a>(carrier: &'a Player) -> CarryInput<'a> {
    CarryInput {
        carrier,
        start_position: Coordinates { x_meters: 20.0, y_meters: 30.0 },
        target_position: Coordinates { x_meters: 30.0, y_meters: 30.0 },
        duration_seconds: 2.0,
        style: CarryStyle::Normal,
        defender: None,
        control_roll: 0.0,
        contest_roll: 0.0,
    }
}

#[test]
fn unopposed_carry_retains_ball_and_moves_towards_target() {
    let carrier = player(1, 5);
    let result = resolve_carry(base_input(&carrier)).unwrap();

    assert_eq!(result.outcome, CarryOutcome::Retained);
    assert_eq!(result.ball_position, result.player_position);
    assert!(result.player_position.x_meters > 20.0);
    assert!(result.player_position.x_meters <= 30.0);
    assert_eq!(result.success_probability, 1.0);
}

#[test]
fn successful_dribble_beats_defender() {
    let carrier = player(1, 5);
    let defender = player(2, 15);
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates { x_meters: 22.0, y_meters: 30.0 },
        pressure: 0.2,
    });
    input.control_roll = 0.0;

    let result = resolve_carry(input).unwrap();
    assert_eq!(result.outcome, CarryOutcome::DribbledPast);
    assert_eq!(result.ball_position, result.player_position);
}

#[test]
fn failed_dribble_can_become_dispossession() {
    let carrier = player(1, 5);
    let defender = player(2, 20);
    let defender_position = Coordinates { x_meters: 22.0, y_meters: 30.0 };
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: defender_position,
        pressure: 1.0,
    });
    input.control_roll = 0.999;
    input.contest_roll = 0.5;

    let result = resolve_carry(input).unwrap();
    assert_eq!(result.outcome, CarryOutcome::Dispossessed);
    assert_eq!(result.ball_position, defender_position);
    assert!(result.distance_moved_meters < 10.0);
}

#[test]
fn failed_challenge_can_leave_a_loose_ball() {
    let carrier = player(1, 5);
    let defender = player(2, 20);
    let defender_position = Coordinates { x_meters: 24.0, y_meters: 34.0 };
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: defender_position,
        pressure: 1.0,
    });
    input.control_roll = 0.999;
    input.contest_roll = 0.9;

    let result = resolve_carry(input).unwrap();
    assert_eq!(result.outcome, CarryOutcome::LooseBall);
    assert_eq!(
        result.ball_position.x_meters,
        (result.player_position.x_meters + defender_position.x_meters) / 2.0
    );
}

#[test]
fn sprinting_changes_movement_and_success_probability() {
    let carrier = player(1, 5);
    let defender = player(2, 10);
    let mut normal = base_input(&carrier);
    normal.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates { x_meters: 22.0, y_meters: 30.0 },
        pressure: 0.3,
    });
    normal.duration_seconds = 0.5;
    let mut sprint = normal;
    sprint.style = CarryStyle::Sprint;

    let normal_result = resolve_carry(normal).unwrap();
    let sprint_result = resolve_carry(sprint).unwrap();
    assert!(sprint_result.distance_moved_meters > normal_result.distance_moved_meters);
    assert!(sprint_result.success_probability < normal_result.success_probability);
}

#[test]
fn invalid_probability_and_off_pitch_positions_are_rejected() {
    let carrier = player(1, 5);
    let mut invalid_roll = base_input(&carrier);
    invalid_roll.control_roll = 1.0;
    assert_eq!(
        resolve_carry(invalid_roll),
        Err(CarryError::InvalidProbabilityInput)
    );

    let mut invalid_position = base_input(&carrier);
    invalid_position.target_position.x_meters = 106.0;
    assert_eq!(
        resolve_carry(invalid_position),
        Err(CarryError::InvalidPosition)
    );
}

#[test]
fn duration_must_be_finite_and_positive() {
    let carrier = player(1, 5);
    let mut input = base_input(&carrier);
    input.duration_seconds = 0.0;
    assert_eq!(resolve_carry(input), Err(CarryError::InvalidDuration));
}
