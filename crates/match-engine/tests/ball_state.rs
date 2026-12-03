// Exercise the implementation without changing the production module exports.
pub use touchline_match_engine::domain;
#[path = "../src/domain/ball.rs"]
mod ball;

use ball::{
    BallLastTouch, BallMovementState, BallPosition, BallState, BallStateError, BallVelocity,
    MAX_BALL_HEIGHT_METERS, PITCH_LENGTH_METERS, PITCH_WIDTH_METERS,
};
use domain::model::{PlayerId, TeamId};

fn position(x: f32, y: f32, z: f32) -> BallPosition {
    BallPosition::new(x, y, z)
}

fn stationary() -> BallState {
    BallState::new(
        position(52.5, 34.0, 0.0),
        BallVelocity::ZERO,
        BallMovementState::Stationary,
        None,
        None,
    )
    .unwrap()
}

fn rolling(vx: f32, vy: f32) -> BallState {
    BallState::new(
        position(52.5, 34.0, 0.0),
        BallVelocity::new(vx, vy, 0.0),
        BallMovementState::Rolling,
        None,
        None,
    )
    .unwrap()
}

fn airborne(z: f32, velocity: BallVelocity) -> BallState {
    BallState::new(
        position(52.5, 34.0, z),
        velocity,
        BallMovementState::Airborne,
        None,
        None,
    )
    .unwrap()
}

#[test]
fn stationary_ground_ball_and_valid_no_touch_are_supported() {
    let ball = stationary();
    assert_eq!(ball.position(), position(52.5, 34.0, 0.0));
    assert_eq!(ball.velocity(), BallVelocity::ZERO);
    assert_eq!(ball.movement_state(), BallMovementState::Stationary);
    assert_eq!(ball.last_touch(), None);
    assert!(ball.validate().is_ok());
}

#[test]
fn rolling_requires_horizontal_motion_and_zero_vertical_velocity() {
    for velocity in [
        BallVelocity::new(1.0, 0.0, 0.0),
        BallVelocity::new(-1.0, 0.0, 0.0),
        BallVelocity::new(0.0, 1.0, 0.0),
        BallVelocity::new(0.0, -1.0, 0.0),
        BallVelocity::new(1.0, -2.0, 0.0),
    ] {
        assert!(BallState::new(
            position(10.0, 10.0, 0.0),
            velocity,
            BallMovementState::Rolling,
            None,
            None,
        )
        .is_ok());
    }
    assert_eq!(
        BallState::new(
            position(10.0, 10.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Rolling,
            None,
            None,
        )
        .unwrap_err(),
        BallStateError::InconsistentMovementState
    );
}

#[test]
fn airborne_ball_accepts_positive_height_and_vertical_motion() {
    let ball = airborne(1.25, BallVelocity::new(3.0, -2.0, 4.5));
    assert_eq!(ball.movement_state(), BallMovementState::Airborne);
    assert_eq!(ball.position().height_meters, 1.25);
    assert_eq!(ball.velocity().z_meters_per_second, 4.5);
}

#[test]
fn airborne_ball_at_apex_may_have_zero_velocity() {
    assert!(airborne(2.0, BallVelocity::ZERO).validate().is_ok());
}

#[test]
fn pitch_corners_and_edges_are_inclusive() {
    let valid = [
        (0.0, 0.0),
        (0.0, PITCH_WIDTH_METERS),
        (PITCH_LENGTH_METERS, 0.0),
        (PITCH_LENGTH_METERS, PITCH_WIDTH_METERS),
        (0.0, 34.0),
        (PITCH_LENGTH_METERS, 34.0),
        (52.5, 0.0),
        (52.5, PITCH_WIDTH_METERS),
    ];
    for (x, y) in valid {
        assert!(
            position(x, y, 0.0).validate().is_ok(),
            "expected valid ({x}, {y})"
        );
    }
}

#[test]
fn coordinates_just_inside_each_pitch_boundary_are_valid() {
    for (x, y) in [
        (0.001, 34.0),
        (PITCH_LENGTH_METERS - 0.001, 34.0),
        (52.5, 0.001),
        (52.5, PITCH_WIDTH_METERS - 0.001),
    ] {
        assert!(position(x, y, 0.0).validate().is_ok());
    }
}

#[test]
fn maximum_height_is_valid_for_an_airborne_ball_at_a_pitch_corner() {
    let ball = BallState::new(
        position(
            PITCH_LENGTH_METERS,
            PITCH_WIDTH_METERS,
            MAX_BALL_HEIGHT_METERS,
        ),
        BallVelocity::ZERO,
        BallMovementState::Airborne,
        None,
        None,
    );
    assert!(ball.is_ok());
}

#[test]
fn coordinates_just_outside_each_pitch_boundary_are_rejected() {
    let invalid = [
        (-f32::EPSILON, 34.0),
        (PITCH_LENGTH_METERS + f32::EPSILON, 34.0),
        (52.5, -f32::EPSILON),
        (52.5, PITCH_WIDTH_METERS + f32::EPSILON),
    ];
    for (x, y) in invalid {
        assert_eq!(
            position(x, y, 0.0).validate(),
            Err(BallStateError::InvalidCoordinates),
            "expected invalid ({x}, {y})"
        );
    }
}

#[test]
fn negative_coordinates_are_rejected() {
    assert_eq!(
        position(-1.0, 0.0, 0.0).validate(),
        Err(BallStateError::InvalidCoordinates)
    );
    assert_eq!(
        position(0.0, -1.0, 0.0).validate(),
        Err(BallStateError::InvalidCoordinates)
    );
}

#[test]
fn non_finite_horizontal_coordinates_are_rejected() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            position(value, 10.0, 0.0).validate(),
            Err(BallStateError::InvalidCoordinates)
        );
        assert_eq!(
            position(10.0, value, 0.0).validate(),
            Err(BallStateError::InvalidCoordinates)
        );
    }
}

#[test]
fn extreme_finite_horizontal_coordinates_are_rejected_as_out_of_bounds() {
    for value in [f32::MAX, f32::MIN] {
        assert_eq!(
            position(value, 10.0, 0.0).validate(),
            Err(BallStateError::InvalidCoordinates)
        );
        assert_eq!(
            position(10.0, value, 0.0).validate(),
            Err(BallStateError::InvalidCoordinates)
        );
    }
}

#[test]
fn zero_and_maximum_height_are_inclusive() {
    assert!(position(1.0, 1.0, 0.0).validate().is_ok());
    assert!(position(1.0, 1.0, MAX_BALL_HEIGHT_METERS)
        .validate()
        .is_ok());
}

#[test]
fn negative_and_over_limit_heights_are_rejected() {
    for height in [-f32::EPSILON, MAX_BALL_HEIGHT_METERS + f32::EPSILON] {
        assert_eq!(
            position(1.0, 1.0, height).validate(),
            Err(BallStateError::InvalidHeight)
        );
    }
}

#[test]
fn non_finite_heights_are_rejected() {
    for height in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            position(1.0, 1.0, height).validate(),
            Err(BallStateError::InvalidHeight)
        );
    }
}

#[test]
fn velocity_accepts_negative_zero_and_each_axis_direction() {
    for velocity in [
        BallVelocity::new(1.0, 0.0, 0.0),
        BallVelocity::new(-1.0, 0.0, 0.0),
        BallVelocity::new(0.0, 1.0, 0.0),
        BallVelocity::new(0.0, -1.0, 0.0),
        BallVelocity::new(0.0, 0.0, 1.0),
        BallVelocity::new(0.0, 0.0, -1.0),
        BallVelocity::new(-1.0, -2.0, -3.0),
        BallVelocity::ZERO,
    ] {
        assert!(velocity.validate().is_ok());
    }
}

#[test]
fn non_finite_velocity_components_are_rejected_individually() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            BallVelocity::new(value, 0.0, 0.0).validate(),
            Err(BallStateError::InvalidVelocity)
        );
        assert_eq!(
            BallVelocity::new(0.0, value, 0.0).validate(),
            Err(BallStateError::InvalidVelocity)
        );
        assert_eq!(
            BallVelocity::new(0.0, 0.0, value).validate(),
            Err(BallStateError::InvalidVelocity)
        );
    }
}

#[test]
fn extreme_finite_velocity_is_allowed_because_no_speed_cap_is_defined() {
    assert!(BallVelocity::new(f32::MAX, f32::MIN, 0.0)
        .validate()
        .is_ok());
    assert!(rolling(f32::MAX, f32::MIN).validate().is_ok());
}

#[test]
fn stationary_requires_ground_level_and_zero_velocity() {
    let cases = [
        (position(1.0, 1.0, 0.1), BallVelocity::ZERO),
        (position(1.0, 1.0, 0.0), BallVelocity::new(0.1, 0.0, 0.0)),
        (position(1.0, 1.0, 0.0), BallVelocity::new(0.0, 0.0, -0.1)),
    ];
    for (position, velocity) in cases {
        assert_eq!(
            BallState::new(
                position,
                velocity,
                BallMovementState::Stationary,
                None,
                None
            ),
            Err(BallStateError::InconsistentMovementState)
        );
    }
}

#[test]
fn rolling_requires_ground_level_and_zero_vertical_velocity() {
    let cases = [
        (position(1.0, 1.0, 0.1), BallVelocity::new(1.0, 0.0, 0.0)),
        (position(1.0, 1.0, 0.0), BallVelocity::new(1.0, 0.0, 0.1)),
    ];
    for (position, velocity) in cases {
        assert_eq!(
            BallState::new(position, velocity, BallMovementState::Rolling, None, None),
            Err(BallStateError::InconsistentMovementState)
        );
    }
}

#[test]
fn airborne_requires_strictly_positive_height() {
    for height in [0.0, -1.0] {
        let expected = if height < 0.0 {
            BallStateError::InvalidHeight
        } else {
            BallStateError::InconsistentMovementState
        };
        assert_eq!(
            BallState::new(
                position(1.0, 1.0, height),
                BallVelocity::new(0.0, 0.0, 1.0),
                BallMovementState::Airborne,
                None,
                None,
            ),
            Err(expected)
        );
    }
}

#[test]
fn last_touch_accepts_team_and_player_pair() {
    let ball = BallState::new(
        position(1.0, 1.0, 0.0),
        BallVelocity::ZERO,
        BallMovementState::Stationary,
        Some(TeamId(7)),
        Some(PlayerId(42)),
    )
    .unwrap();
    assert_eq!(
        ball.last_touch(),
        Some(BallLastTouch {
            team_id: TeamId(7),
            player_id: PlayerId(42)
        })
    );
}

#[test]
fn last_touch_rejects_either_half_of_a_pair() {
    let cases = [(Some(TeamId(1)), None), (None, Some(PlayerId(2)))];
    for (team, player) in cases {
        assert_eq!(
            BallState::new(
                position(1.0, 1.0, 0.0),
                BallVelocity::ZERO,
                BallMovementState::Stationary,
                team,
                player,
            ),
            Err(BallStateError::InconsistentLastTouch)
        );
    }
}

#[test]
fn valid_position_update_commits_new_position() {
    let mut ball = stationary();
    let new_position = position(0.0, PITCH_WIDTH_METERS, 0.0);
    assert!(ball.update_position(new_position).is_ok());
    assert_eq!(ball.position(), new_position);
}

#[test]
fn invalid_position_update_is_atomic() {
    let mut ball = stationary();
    let before = ball;
    assert_eq!(
        ball.update_position(position(PITCH_LENGTH_METERS + 1.0, 20.0, 0.0)),
        Err(BallStateError::InvalidCoordinates)
    );
    assert_eq!(ball, before);
}

#[test]
fn position_update_rejects_state_inconsistency_atomically() {
    let mut ball = airborne(1.0, BallVelocity::new(0.0, 0.0, -1.0));
    let before = ball;
    assert_eq!(
        ball.update_position(position(10.0, 10.0, 0.0)),
        Err(BallStateError::InconsistentMovementState)
    );
    assert_eq!(ball, before);
}

#[test]
fn valid_velocity_update_commits_new_velocity() {
    let velocity = BallVelocity::new(0.0, 0.0, 2.0);
    let mut airborne_ball = airborne(1.0, BallVelocity::ZERO);
    assert!(airborne_ball.update_velocity(velocity).is_ok());
    assert_eq!(airborne_ball.velocity(), velocity);
}

#[test]
fn invalid_velocity_update_is_atomic() {
    let mut ball = rolling(1.0, 0.0);
    let before = ball;
    assert_eq!(
        ball.update_velocity(BallVelocity::new(0.0, 0.0, 1.0)),
        Err(BallStateError::InconsistentMovementState)
    );
    assert_eq!(ball, before);
    assert_eq!(
        ball.update_velocity(BallVelocity::new(f32::NAN, 0.0, 0.0)),
        Err(BallStateError::InvalidVelocity)
    );
    assert_eq!(ball, before);
}

#[test]
fn movement_state_update_is_atomic_when_incompatible() {
    let mut ball = rolling(1.0, 0.0);
    let before = ball;
    assert_eq!(
        ball.update_movement_state(BallMovementState::Stationary),
        Err(BallStateError::InconsistentMovementState)
    );
    assert_eq!(ball, before);
}

#[test]
fn last_touch_update_is_atomic_and_can_clear_attribution() {
    let mut ball = stationary();
    assert_eq!(
        ball.update_last_touch(Some(TeamId(1)), None),
        Err(BallStateError::InconsistentLastTouch)
    );
    assert_eq!(ball.last_touch(), None);
    ball.update_last_touch(Some(TeamId(1)), Some(PlayerId(9)))
        .unwrap();
    assert_eq!(ball.last_touch().unwrap().player_id, PlayerId(9));
    ball.update_last_touch(None, None).unwrap();
    assert_eq!(ball.last_touch(), None);
}

#[test]
fn combined_update_commits_all_fields_together() {
    let mut ball = stationary();
    let new_position = position(105.0, 68.0, 1.0);
    let new_velocity = BallVelocity::new(-2.0, 3.0, 4.0);
    assert!(ball
        .update(
            new_position,
            new_velocity,
            BallMovementState::Airborne,
            Some(TeamId(2)),
            Some(PlayerId(11)),
        )
        .is_ok());
    assert_eq!(ball.position(), new_position);
    assert_eq!(ball.velocity(), new_velocity);
    assert_eq!(ball.movement_state(), BallMovementState::Airborne);
    assert_eq!(ball.last_touch().unwrap().team_id, TeamId(2));
}

#[test]
fn combined_update_failure_is_fully_atomic_for_each_validation_class() {
    let invalid_updates = [
        (
            position(-1.0, 1.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Stationary,
            None,
            None,
            BallStateError::InvalidCoordinates,
        ),
        (
            position(1.0, 1.0, f32::NAN),
            BallVelocity::ZERO,
            BallMovementState::Stationary,
            None,
            None,
            BallStateError::InvalidHeight,
        ),
        (
            position(1.0, 1.0, 0.0),
            BallVelocity::new(f32::INFINITY, 0.0, 0.0),
            BallMovementState::Stationary,
            None,
            None,
            BallStateError::InvalidVelocity,
        ),
        (
            position(1.0, 1.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Rolling,
            None,
            None,
            BallStateError::InconsistentMovementState,
        ),
        (
            position(1.0, 1.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Stationary,
            Some(TeamId(1)),
            None,
            BallStateError::InconsistentLastTouch,
        ),
    ];
    for (position, velocity, state, team, player, expected) in invalid_updates {
        let mut ball = stationary();
        let before = ball;
        assert_eq!(
            ball.update(position, velocity, state, team, player),
            Err(expected)
        );
        assert_eq!(ball, before);
    }
}

#[test]
fn repeated_identical_updates_are_deterministic_and_idempotent() {
    let mut ball = stationary();
    let snapshot = ball;
    for _ in 0..10 {
        ball.update(
            position(52.5, 34.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Stationary,
            None,
            None,
        )
        .unwrap();
        assert_eq!(ball, snapshot);
    }
}
