//! Integration tests for deterministic shot resolution.
//!
//! The shooting module is not wired into the simulation module tree on this
//! agent branch, so it is included by path until the coordinator integrates it.
pub use touchline_match_engine::{Coordinates, PlayerAttributes};

mod domain {
    pub mod pitch {
        pub use touchline_match_engine::domain::pitch::*;
    }
}

#[path = "../src/simulation/actions/shot.rs"]
mod shot;

use shot::{
    calculate_shot_geometry, resolve_shot, GoalSide, ShotError, ShotOutcome, ShotRequest,
    ShotRolls, ShotType,
};

fn point(x_meters: f32, y_meters: f32) -> Coordinates {
    Coordinates {
        x_meters,
        y_meters,
    }
}

fn request<'a>(
    shooter: &'a PlayerAttributes,
    shot_type: ShotType,
    rolls: ShotRolls,
) -> ShotRequest<'a> {
    ShotRequest {
        shooter,
        origin: point(95.0, 34.0),
        goal_side: GoalSide::Right,
        shot_type,
        defensive_pressure: 0,
        goalkeeper_save_probability_percent: 0,
        rolls,
    }
}

#[test]
fn geometry_calculates_distance_and_opening_angle_for_right_goal() {
    let geometry = calculate_shot_geometry(point(90.0, 34.0), GoalSide::Right).unwrap();

    assert!((geometry.distance_to_goal_meters - 15.0).abs() < 0.001);
    assert!(geometry.angle_degrees > 0.0);
    assert!(geometry.angle_degrees < 180.0);
    assert_eq!(geometry.goal_center, point(105.0, 34.0));
}

#[test]
fn geometry_supports_both_attacking_directions() {
    let right = calculate_shot_geometry(point(90.0, 34.0), GoalSide::Right).unwrap();
    let left = calculate_shot_geometry(point(15.0, 34.0), GoalSide::Left).unwrap();

    assert!((right.distance_to_goal_meters - left.distance_to_goal_meters).abs() < 0.001);
    assert!((right.angle_degrees - left.angle_degrees).abs() < 0.001);
    assert_eq!(left.goal_center, point(0.0, 34.0));
}

#[test]
fn geometry_rejects_origins_outside_the_pitch() {
    assert_eq!(
        calculate_shot_geometry(point(105.1, 34.0), GoalSide::Left),
        Err(ShotError::OriginOutsidePitch)
    );
    assert_eq!(
        calculate_shot_geometry(point(f32::NAN, 34.0), GoalSide::Left),
        Err(ShotError::OriginOutsidePitch)
    );
}

#[test]
fn high_quality_unpressured_shot_can_score() {
    let attributes = PlayerAttributes {
        finishing: 20,
        technique: 20,
        composure: 20,
        long_shots: 20,
        ..PlayerAttributes::default()
    };
    let result = resolve_shot(request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 0,
            save: 99,
        },
    ))
    .unwrap();

    assert_eq!(result.outcome, ShotOutcome::Goal);
    assert!(result.accuracy_probability_percent > 50);
    assert_eq!(result.save_probability_percent, 0);
}

#[test]
fn on_target_attempt_can_be_saved() {
    let attributes = PlayerAttributes::default();
    let mut shot_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 0,
            save: 0,
        },
    );
    shot_request.goalkeeper_save_probability_percent = 100;

    let result = resolve_shot(shot_request).unwrap();

    assert_eq!(result.outcome, ShotOutcome::Saved);
    assert_eq!(result.save_probability_percent, 100);
}

#[test]
fn defensive_pressure_can_produce_a_block() {
    let attributes = PlayerAttributes::default();
    let mut shot_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 0,
            accuracy: 0,
            save: 99,
        },
    );
    shot_request.defensive_pressure = 100;

    let result = resolve_shot(shot_request).unwrap();

    assert_eq!(result.outcome, ShotOutcome::Blocked);
    assert!(result.block_probability_percent > 3);
}

#[test]
fn low_skill_distant_attempt_can_miss() {
    let attributes = PlayerAttributes {
        finishing: 1,
        technique: 1,
        composure: 1,
        long_shots: 1,
        ..PlayerAttributes::default()
    };
    let mut shot_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 99,
            save: 99,
        },
    );
    shot_request.origin = point(15.0, 8.0);

    let result = resolve_shot(shot_request).unwrap();

    assert_eq!(result.outcome, ShotOutcome::Missed);
    assert!(result.accuracy_probability_percent < 99);
}

#[test]
fn shot_type_changes_accuracy_and_save_difficulty() {
    let attributes = PlayerAttributes::default();
    let rolls = ShotRolls {
        block: 99,
        accuracy: 0,
        save: 99,
    };
    let mut normal = request(&attributes, ShotType::Normal, rolls);
    normal.goalkeeper_save_probability_percent = 50;
    let mut placed = normal;
    placed.shot_type = ShotType::Placed;
    let mut powerful = normal;
    powerful.shot_type = ShotType::Powerful;

    let normal_result = resolve_shot(normal).unwrap();
    let placed_result = resolve_shot(placed).unwrap();
    let powerful_result = resolve_shot(powerful).unwrap();

    assert!(placed_result.accuracy_probability_percent > normal_result.accuracy_probability_percent);
    assert!(normal_result.accuracy_probability_percent > powerful_result.accuracy_probability_percent);
    assert!(powerful_result.save_probability_percent < normal_result.save_probability_percent);
}

#[test]
fn resolver_rejects_invalid_attributes_and_probability_inputs() {
    let mut invalid_attributes = PlayerAttributes::default();
    invalid_attributes.finishing = 0;
    assert_eq!(
        resolve_shot(request(
            &invalid_attributes,
            ShotType::Normal,
            ShotRolls {
                block: 99,
                accuracy: 0,
                save: 99,
            },
        )),
        Err(ShotError::InvalidShooterAttributes)
    );

    let attributes = PlayerAttributes::default();
    let rolls = ShotRolls {
        block: 99,
        accuracy: 0,
        save: 99,
    };

    let mut invalid_pressure = request(&attributes, ShotType::Normal, rolls);
    invalid_pressure.defensive_pressure = 101;
    assert_eq!(
        resolve_shot(invalid_pressure),
        Err(ShotError::DefensivePressureOutOfRange)
    );

    let mut invalid_save_probability = request(&attributes, ShotType::Normal, rolls);
    invalid_save_probability.goalkeeper_save_probability_percent = 101;
    assert_eq!(
        resolve_shot(invalid_save_probability),
        Err(ShotError::SaveProbabilityOutOfRange)
    );

    let mut invalid_roll = request(&attributes, ShotType::Normal, rolls);
    invalid_roll.rolls.accuracy = 100;
    assert_eq!(
        resolve_shot(invalid_roll),
        Err(ShotError::RollOutOfRange)
    );
}

#[test]
fn resolver_rejects_an_origin_outside_the_pitch() {
    let attributes = PlayerAttributes::default();
    let mut shot_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 0,
            save: 99,
        },
    );
    shot_request.origin = point(106.0, 34.0);

    assert_eq!(
        resolve_shot(shot_request),
        Err(ShotError::OriginOutsidePitch)
    );
}

#[test]
fn resolution_is_deterministic_for_identical_inputs() {
    let attributes = PlayerAttributes::default();
    let shot_request = request(
        &attributes,
        ShotType::Powerful,
        ShotRolls {
            block: 24,
            accuracy: 37,
            save: 51,
        },
    );

    assert_eq!(
        resolve_shot(shot_request),
        resolve_shot(shot_request)
    );
}


#[test]
fn long_shot_attribute_improves_accuracy_from_distance() {
    let low_long_shots = PlayerAttributes {
        long_shots: 1,
        ..PlayerAttributes::default()
    };
    let high_long_shots = PlayerAttributes {
        long_shots: 20,
        ..PlayerAttributes::default()
    };
    let rolls = ShotRolls {
        block: 99,
        accuracy: 0,
        save: 99,
    };
    let mut low_request = request(&low_long_shots, ShotType::Normal, rolls);
    low_request.origin = point(75.0, 34.0);
    let mut high_request = low_request;
    high_request.shooter = &high_long_shots;

    let low_result = resolve_shot(low_request).unwrap();
    let high_result = resolve_shot(high_request).unwrap();

    assert!(
        high_result.accuracy_probability_percent > low_result.accuracy_probability_percent
    );
}

#[test]
fn defensive_pressure_reduces_shot_accuracy() {
    let attributes = PlayerAttributes::default();
    let rolls = ShotRolls {
        block: 99,
        accuracy: 0,
        save: 99,
    };
    let unpressured = request(&attributes, ShotType::Normal, rolls);
    let mut pressured = unpressured;
    pressured.defensive_pressure = 100;

    let unpressured_result = resolve_shot(unpressured).unwrap();
    let pressured_result = resolve_shot(pressured).unwrap();

    assert!(
        pressured_result.accuracy_probability_percent
            < unpressured_result.accuracy_probability_percent
    );
}


#[test]
fn geometry_angles_are_finite_and_bounded_across_both_attacking_directions() {
    for (goal_side, x) in [(GoalSide::Right, 95.0), (GoalSide::Left, 10.0)] {
        let centre = calculate_shot_geometry(point(x, 34.0), goal_side).unwrap();
        let near_post = calculate_shot_geometry(point(x, 32.0), goal_side).unwrap();
        let wide = calculate_shot_geometry(point(x, 0.0), goal_side).unwrap();

        for geometry in [centre, near_post, wide] {
            assert!(geometry.angle_degrees.is_finite());
            assert!((0.0..=180.0).contains(&geometry.angle_degrees));
        }

        assert!(centre.angle_degrees > near_post.angle_degrees);
        assert!(near_post.angle_degrees > wide.angle_degrees);
    }
}

#[test]
fn geometry_is_finite_at_both_goal_lines() {
    for (goal_side, x) in [(GoalSide::Left, 0.0), (GoalSide::Right, 105.0)] {
        let geometry = calculate_shot_geometry(point(x, 34.0), goal_side).unwrap();

        assert!(geometry.angle_degrees.is_finite());
        assert!((0.0..=180.0).contains(&geometry.angle_degrees));
        assert!((geometry.angle_degrees - 180.0).abs() < 0.001);
        assert_eq!(geometry.distance_to_goal_meters, 0.0);
    }
}

#[test]
fn block_accuracy_and_save_rolls_use_strict_probability_thresholds() {
    let attributes = PlayerAttributes::default();

    // At zero pressure, the normal-shot block probability is exactly 3%.
    let mut block_below = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 2,
            accuracy: 0,
            save: 0,
        },
    );
    let blocked = resolve_shot(block_below).unwrap();
    assert_eq!(blocked.block_probability_percent, 3);
    assert_eq!(blocked.outcome, ShotOutcome::Blocked);

    block_below.rolls.block = 3;
    assert_eq!(
        resolve_shot(block_below).unwrap().outcome,
        ShotOutcome::Goal
    );

    // The accuracy roll succeeds only when it is strictly below the
    // calculated on-target probability.
    let mut accuracy_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 0,
            save: 99,
        },
    );
    let accuracy_probability =
        resolve_shot(accuracy_request).unwrap().accuracy_probability_percent;
    accuracy_request.rolls.accuracy = accuracy_probability - 1;
    assert_eq!(
        resolve_shot(accuracy_request).unwrap().outcome,
        ShotOutcome::Goal
    );
    accuracy_request.rolls.accuracy = accuracy_probability;
    assert_eq!(
        resolve_shot(accuracy_request).unwrap().outcome,
        ShotOutcome::Missed
    );

    // A save also requires a roll strictly below the effective save chance.
    let mut save_request = request(
        &attributes,
        ShotType::Normal,
        ShotRolls {
            block: 99,
            accuracy: 0,
            save: 49,
        },
    );
    save_request.goalkeeper_save_probability_percent = 50;
    assert_eq!(
        resolve_shot(save_request).unwrap().outcome,
        ShotOutcome::Saved
    );
    save_request.rolls.save = 50;
    assert_eq!(
        resolve_shot(save_request).unwrap().outcome,
        ShotOutcome::Goal
    );
}

#[test]
fn probability_outputs_stay_within_percent_bounds_at_attribute_and_pressure_extremes() {
    let mut minimum_attributes = PlayerAttributes::default();
    let mut maximum_attributes = PlayerAttributes::default();
    for rating in minimum_attributes.ratings() {
        assert!((1..=20).contains(&rating));
    }
    minimum_attributes.finishing = 1;
    minimum_attributes.technique = 1;
    minimum_attributes.composure = 1;
    minimum_attributes.long_shots = 1;
    maximum_attributes.finishing = 20;
    maximum_attributes.technique = 20;
    maximum_attributes.composure = 20;
    maximum_attributes.long_shots = 20;

    let origins = [
        point(0.0, 0.0),
        point(0.0, 68.0),
        point(52.5, 34.0),
        point(105.0, 0.0),
        point(105.0, 68.0),
    ];

    for shooter in [&minimum_attributes, &maximum_attributes] {
        assert!(shooter.is_valid());
        for origin in origins {
            for goal_side in [GoalSide::Left, GoalSide::Right] {
                for shot_type in [ShotType::Normal, ShotType::Placed, ShotType::Powerful] {
                    for pressure in [0, 100] {
                        for baseline_save in [0, 100] {
                            let mut shot_request = request(
                                shooter,
                                shot_type,
                                ShotRolls {
                                    block: 99,
                                    accuracy: 99,
                                    save: 99,
                                },
                            );
                            shot_request.origin = origin;
                            shot_request.goal_side = goal_side;
                            shot_request.defensive_pressure = pressure;
                            shot_request.goalkeeper_save_probability_percent = baseline_save;

                            let result = resolve_shot(shot_request).unwrap();
                            assert!(
                                (0..=100).contains(&result.accuracy_probability_percent)
                            );
                            assert!(
                                (0..=100).contains(&result.block_probability_percent)
                            );
                            assert!((0..=100).contains(&result.save_probability_percent));
                            assert!(result.geometry.angle_degrees.is_finite());
                            assert!((0.0..=180.0).contains(&result.geometry.angle_degrees));
                        }
                    }
                }
            }
        }
    }
}
