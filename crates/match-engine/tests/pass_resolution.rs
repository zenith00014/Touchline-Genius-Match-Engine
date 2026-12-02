// The action module is not registered in the crate's existing module tree yet.
// Include the owned source file directly so this branch can test it without
// changing a shared mod.rs; normal crate integration can declare the module later.
mod domain {
    pub mod event {
        pub use touchline_match_engine::domain::event::Coordinates;
    }

    pub mod model {
        pub use touchline_match_engine::domain::model::{Player, PlayerId, TeamId};
    }
}

#[path = "../src/simulation/actions/pass.rs"]
mod pass;

use pass::{
    resolve_pass, PassAttempt, PassError, PassLength, PassOutcome, PassTrajectory,
};
use touchline_match_engine::domain::event::Coordinates;
use touchline_match_engine::domain::model::{
    Player, PlayerAttributes, PlayerId, PlayerPosition, TeamId,
};

fn player_with_rating(rating: u8) -> Player {
    Player {
        id: PlayerId(7),
        name: "Passer".to_owned(),
        shirt_number: 8,
        position: PlayerPosition::CentralMidfielder,
        attributes: PlayerAttributes {
            passing: rating,
            technique: rating,
            vision: rating,
            decisions: rating,
            ..PlayerAttributes::default()
        },
        condition: 100,
    }
}

fn attempt<'a>(
    passer: &'a Player,
    target: Coordinates,
    trajectory: PassTrajectory,
    pressure: u8,
    resolution_roll: u8,
) -> PassAttempt<'a> {
    PassAttempt {
        team_id: TeamId(2),
        passer,
        receiver_id: Some(PlayerId(11)),
        origin: Coordinates {
            x_meters: 20.0,
            y_meters: 20.0,
        },
        target,
        trajectory,
        pressure,
        resolution_roll,
    }
}

#[test]
fn skilled_short_ground_pass_completes_and_reaches_target() {
    let passer = player_with_rating(20);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let result = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        99,
    ))
    .unwrap();

    assert_eq!(result.team_id, TeamId(2));
    assert_eq!(result.passer_id, PlayerId(7));
    assert_eq!(result.receiver_id, Some(PlayerId(11)));
    assert_eq!(result.length, PassLength::Short);
    assert_eq!(result.accuracy_percent, 100);
    assert_eq!(result.outcome, PassOutcome::Completed);
    assert_eq!(result.intended_destination, target);
    assert_eq!(result.ball_destination, target);
    assert!((result.distance_meters - 10.0).abs() < 0.001);
}

#[test]
fn pass_length_bands_are_selected_from_measured_distance() {
    let passer = player_with_rating(20);
    let short = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 35.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let medium = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 45.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let long = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 55.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();

    assert_eq!(short.length, PassLength::Short);
    assert_eq!(medium.length, PassLength::Medium);
    assert_eq!(long.length, PassLength::Long);
    assert!(short.accuracy_percent > medium.accuracy_percent);
    assert!(medium.accuracy_percent > long.accuracy_percent);
}

#[test]
fn aerial_pass_has_lower_accuracy_than_ground_pass() {
    let passer = player_with_rating(20);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let ground = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let aerial = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Aerial,
        0,
        0,
    ))
    .unwrap();

    assert_eq!(ground.accuracy_percent, 100);
    assert_eq!(aerial.accuracy_percent, 92);
}

#[test]
fn defensive_pressure_reduces_pass_accuracy() {
    let passer = player_with_rating(20);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let unpressured = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let pressured = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        100,
        0,
    ))
    .unwrap();

    assert_eq!(unpressured.accuracy_percent, 100);
    assert_eq!(pressured.accuracy_percent, 75);
}

#[test]
fn failed_pass_is_intercepted_at_path_midpoint() {
    let passer = player_with_rating(10);
    let target = Coordinates {
        x_meters: 40.0,
        y_meters: 30.0,
    };

    let result = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        99,
    ))
    .unwrap();

    assert_eq!(result.outcome, PassOutcome::Intercepted);
    assert_eq!(
        result.ball_destination,
        Coordinates {
            x_meters: 30.0,
            y_meters: 25.0,
        }
    );
    assert_eq!(result.intended_destination, target);
}

#[test]
fn identical_inputs_produce_identical_results() {
    let passer = player_with_rating(14);
    let input = attempt(
        &passer,
        Coordinates {
            x_meters: 52.0,
            y_meters: 27.0,
        },
        PassTrajectory::Aerial,
        45,
        37,
    );

    assert_eq!(
        resolve_pass(input).unwrap(),
        resolve_pass(input).unwrap()
    );
}

#[test]
fn invalid_coordinates_pressure_and_roll_are_rejected() {
    let passer = player_with_rating(10);
    let valid_target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let mut invalid_origin = attempt(
        &passer,
        valid_target,
        PassTrajectory::Ground,
        0,
        0,
    );
    invalid_origin.origin.x_meters = -1.0;
    assert_eq!(
        resolve_pass(invalid_origin).unwrap_err(),
        PassError::OriginOutsidePitch
    );

    let mut invalid_target = attempt(
        &passer,
        valid_target,
        PassTrajectory::Ground,
        0,
        0,
    );
    invalid_target.target.y_meters = 69.0;
    assert_eq!(
        resolve_pass(invalid_target).unwrap_err(),
        PassError::TargetOutsidePitch
    );

    let invalid_pressure = attempt(
        &passer,
        valid_target,
        PassTrajectory::Ground,
        101,
        0,
    );
    assert_eq!(
        resolve_pass(invalid_pressure).unwrap_err(),
        PassError::PressureOutOfRange(101)
    );

    let invalid_roll = attempt(
        &passer,
        valid_target,
        PassTrajectory::Ground,
        0,
        100,
    );
    assert_eq!(
        resolve_pass(invalid_roll).unwrap_err(),
        PassError::ResolutionRollOutOfRange(100)
    );
}

#[test]
fn zero_distance_and_invalid_passer_are_rejected() {
    let passer = player_with_rating(10);
    let same_position = Coordinates {
        x_meters: 20.0,
        y_meters: 20.0,
    };
    assert_eq!(
        resolve_pass(attempt(
            &passer,
            same_position,
            PassTrajectory::Ground,
            0,
            0,
        ))
        .unwrap_err(),
        PassError::ZeroDistance
    );

    let mut invalid_passer = player_with_rating(10);
    invalid_passer.condition = 101;
    assert!(matches!(
        resolve_pass(attempt(
            &invalid_passer,
            Coordinates {
                x_meters: 30.0,
                y_meters: 20.0,
            },
            PassTrajectory::Ground,
            0,
            0,
        )),
        Err(PassError::InvalidPlayer(_))
    ));
}

#[test]
fn passer_attributes_improve_pass_accuracy() {
    let weaker = player_with_rating(5);
    let stronger = player_with_rating(15);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let weaker_result = resolve_pass(attempt(
        &weaker,
        target,
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let stronger_result = resolve_pass(attempt(
        &stronger,
        target,
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();

    assert_eq!(weaker_result.accuracy_percent, 25);
    assert_eq!(stronger_result.accuracy_percent, 75);
    assert!(stronger_result.accuracy_percent > weaker_result.accuracy_percent);
}


#[test]
fn exact_fifteen_and_thirty_metre_boundaries_use_expected_bands() {
    let passer = player_with_rating(10);
    let fifteen = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 35.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();
    let thirty = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 50.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        0,
        0,
    ))
    .unwrap();

    assert_eq!(fifteen.distance_meters, 15.0);
    assert_eq!(fifteen.length, PassLength::Short);
    assert_eq!(fifteen.accuracy_percent, 50);
    assert_eq!(thirty.distance_meters, 30.0);
    assert_eq!(thirty.length, PassLength::Medium);
    assert_eq!(thirty.accuracy_percent, 44);
}

#[test]
fn maximum_pressure_applies_full_pressure_penalty() {
    let passer = player_with_rating(10);
    let result = resolve_pass(attempt(
        &passer,
        Coordinates {
            x_meters: 30.0,
            y_meters: 20.0,
        },
        PassTrajectory::Ground,
        100,
        24,
    ))
    .unwrap();

    assert_eq!(result.accuracy_percent, 25);
    assert_eq!(result.outcome, PassOutcome::Completed);
}

#[test]
fn minimum_and_maximum_valid_attribute_ratings_are_handled() {
    let minimum = player_with_rating(1);
    let maximum = player_with_rating(20);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let minimum_result = resolve_pass(attempt(
        &minimum,
        target,
        PassTrajectory::Ground,
        0,
        4,
    ))
    .unwrap();
    let maximum_result = resolve_pass(attempt(
        &maximum,
        target,
        PassTrajectory::Ground,
        0,
        99,
    ))
    .unwrap();

    assert_eq!(minimum_result.accuracy_percent, 5);
    assert_eq!(minimum_result.outcome, PassOutcome::Completed);
    assert_eq!(maximum_result.accuracy_percent, 100);
    assert_eq!(maximum_result.outcome, PassOutcome::Completed);
}

#[test]
fn resolution_roll_threshold_is_exclusive_and_deterministic() {
    let passer = player_with_rating(10);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let below = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        49,
    ))
    .unwrap();
    let at = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        50,
    ))
    .unwrap();
    let above = resolve_pass(attempt(
        &passer,
        target,
        PassTrajectory::Ground,
        0,
        51,
    ))
    .unwrap();

    assert_eq!(below.accuracy_percent, 50);
    assert_eq!(below.outcome, PassOutcome::Completed);
    assert_eq!(at.outcome, PassOutcome::Intercepted);
    assert_eq!(above.outcome, PassOutcome::Intercepted);
}

#[test]
fn non_finite_origin_and_target_coordinates_are_rejected() {
    let passer = player_with_rating(10);
    let target = Coordinates {
        x_meters: 30.0,
        y_meters: 20.0,
    };

    let mut nan_origin = attempt(&passer, target, PassTrajectory::Ground, 0, 0);
    nan_origin.origin.x_meters = f32::NAN;
    assert_eq!(
        resolve_pass(nan_origin).unwrap_err(),
        PassError::NonFiniteOrigin
    );

    let mut infinite_origin = attempt(&passer, target, PassTrajectory::Ground, 0, 0);
    infinite_origin.origin.y_meters = f32::INFINITY;
    assert_eq!(
        resolve_pass(infinite_origin).unwrap_err(),
        PassError::NonFiniteOrigin
    );

    let mut nan_target = attempt(&passer, target, PassTrajectory::Ground, 0, 0);
    nan_target.target.y_meters = f32::NAN;
    assert_eq!(
        resolve_pass(nan_target).unwrap_err(),
        PassError::NonFiniteTarget
    );

    let mut infinite_target = attempt(&passer, target, PassTrajectory::Ground, 0, 0);
    infinite_target.target.x_meters = f32::NEG_INFINITY;
    assert_eq!(
        resolve_pass(infinite_target).unwrap_err(),
        PassError::NonFiniteTarget
    );
}
