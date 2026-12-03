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
    pub mod pitch {
        pub use touchline_match_engine::domain::pitch::*;
    }
}

#[path = "../src/simulation/actions/carry.rs"]
mod carry;

use carry::{resolve_carry, CarryError, CarryInput, CarryOutcome, CarryStyle, DefenderInput};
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
        start_position: Coordinates {
            x_meters: 20.0,
            y_meters: 30.0,
        },
        target_position: Coordinates {
            x_meters: 30.0,
            y_meters: 30.0,
        },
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
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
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
    let defender_position = Coordinates {
        x_meters: 22.0,
        y_meters: 30.0,
    };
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
    let defender_position = Coordinates {
        x_meters: 24.0,
        y_meters: 34.0,
    };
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
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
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

#[test]
fn zero_distance_target_keeps_all_positions_unchanged() {
    let carrier = player(1, 5);
    let mut input = base_input(&carrier);
    input.target_position = input.start_position;
    let result = resolve_carry(input).unwrap();
    assert_eq!(result.player_position, input.start_position);
    assert_eq!(result.ball_position, input.start_position);
    assert_eq!(result.distance_moved_meters, 0.0);
}

#[test]
fn maximum_duration_never_moves_beyond_target_or_pitch() {
    let carrier = player(1, 5);
    let mut input = base_input(&carrier);
    input.start_position = Coordinates {
        x_meters: 104.0,
        y_meters: 67.0,
    };
    input.target_position = Coordinates {
        x_meters: 105.0,
        y_meters: 68.0,
    };
    input.duration_seconds = 30.0;
    let result = resolve_carry(input).unwrap();
    assert_eq!(result.player_position, input.target_position);
    assert_position_in_bounds(result.player_position);
    assert_position_in_bounds(result.ball_position);
    assert!(result.distance_moved_meters.is_finite());
}

#[test]
fn all_pitch_corners_are_valid_and_preserved_for_zero_distance_carries() {
    let carrier = player(1, 5);
    let corners = [
        Coordinates {
            x_meters: 0.0,
            y_meters: 0.0,
        },
        Coordinates {
            x_meters: 0.0,
            y_meters: 68.0,
        },
        Coordinates {
            x_meters: 105.0,
            y_meters: 0.0,
        },
        Coordinates {
            x_meters: 105.0,
            y_meters: 68.0,
        },
    ];
    for corner in corners {
        let mut input = base_input(&carrier);
        input.start_position = corner;
        input.target_position = corner;
        let result = resolve_carry(input).unwrap();
        assert_eq!(result.player_position, corner);
        assert_eq!(result.ball_position, corner);
        assert_position_in_bounds(result.player_position);
        assert_position_in_bounds(result.ball_position);
    }
}

#[test]
fn each_pitch_edge_accepts_target_and_result_remains_in_bounds() {
    let carrier = player(1, 5);
    let edge_targets = [
        Coordinates {
            x_meters: 0.0,
            y_meters: 34.0,
        },
        Coordinates {
            x_meters: 105.0,
            y_meters: 34.0,
        },
        Coordinates {
            x_meters: 52.5,
            y_meters: 0.0,
        },
        Coordinates {
            x_meters: 52.5,
            y_meters: 68.0,
        },
    ];
    for target in edge_targets {
        let mut input = base_input(&carrier);
        input.start_position = target;
        input.target_position = target;
        let result = resolve_carry(input).unwrap();
        assert_position_in_bounds(result.player_position);
        assert_position_in_bounds(result.ball_position);
    }
}

#[test]
fn distant_defender_is_not_allowed_to_win_the_ball() {
    let carrier = player(1, 5);
    let defender = player(2, 20);
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 80.0,
            y_meters: 60.0,
        },
        pressure: 1.0,
    });
    input.control_roll = 0.999;
    input.contest_roll = 0.0;
    let result = resolve_carry(input).unwrap();
    assert_eq!(result.outcome, CarryOutcome::Retained);
    assert_eq!(result.success_probability, 1.0);
    assert_eq!(result.ball_position, result.player_position);
}

#[test]
fn invalid_defender_attributes_and_pressure_are_rejected() {
    let carrier = player(1, 5);
    let mut defender = player(2, 10);
    defender.attributes.tackling = 0;
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.5,
    });
    assert_eq!(resolve_carry(input), Err(CarryError::InvalidDefender));

    let valid_defender = player(3, 10);
    input.defender = Some(DefenderInput {
        player: &valid_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: f32::NAN,
    });
    assert_eq!(resolve_carry(input), Err(CarryError::InvalidPressure));
}

#[test]
fn extreme_valid_attributes_keep_probability_and_positions_bounded() {
    let mut carrier = player(1, 1);
    carrier.attributes.dribbling = 20;
    carrier.attributes.technique = 20;
    carrier.attributes.decisions = 20;
    carrier.attributes.pace = 20;
    carrier.attributes.acceleration = 20;
    carrier.condition = 100;

    let mut defender = player(2, 20);
    defender.attributes.strength = 20;
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 1.0,
    });
    input.control_roll = 0.999;
    input.contest_roll = 0.9;
    let result = resolve_carry(input).unwrap();

    assert!((0.05..=0.95).contains(&result.success_probability));
    assert!(result.distance_moved_meters.is_finite());
    assert_position_in_bounds(result.player_position);
    assert_position_in_bounds(result.ball_position);
}

#[test]
fn maximum_defender_attributes_and_carrier_minimums_remain_deterministic() {
    let mut carrier = player(1, 5);
    carrier.attributes.dribbling = 1;
    carrier.attributes.technique = 1;
    carrier.attributes.decisions = 1;
    carrier.attributes.pace = 1;
    carrier.attributes.acceleration = 1;
    carrier.condition = 0;

    let mut defender = player(2, 20);
    defender.attributes.strength = 20;
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 1.0,
    });
    input.control_roll = 0.999;
    input.contest_roll = 0.9;
    let first = resolve_carry(input).unwrap();
    let second = resolve_carry(input).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.outcome, CarryOutcome::LooseBall);
    assert_position_in_bounds(first.player_position);
    assert_position_in_bounds(first.ball_position);
}

fn assert_position_in_bounds(position: Coordinates) {
    assert!(position.x_meters.is_finite());
    assert!(position.y_meters.is_finite());
    assert!((0.0..=105.0).contains(&position.x_meters));
    assert!((0.0..=68.0).contains(&position.y_meters));
}

#[test]
fn defender_at_challenge_distance_boundary_is_engaged() {
    let carrier = player(1, 5);
    let defender = player(2, 10);
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 23.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    input.control_roll = 0.0;

    let result = resolve_carry(input).unwrap();
    assert_eq!(result.outcome, CarryOutcome::DribbledPast);
    assert!(result.success_probability < 1.0);
}

#[test]
fn challenge_radius_is_inclusive_and_uses_starting_positions() {
    let carrier = player(1, 5);
    let defender = player(2, 10);

    for (distance, expected) in [
        (2.999, CarryOutcome::DribbledPast),
        (3.0, CarryOutcome::DribbledPast),
        (3.001, CarryOutcome::Retained),
    ] {
        let mut input = base_input(&carrier);
        input.defender = Some(DefenderInput {
            player: &defender,
            position: Coordinates {
                x_meters: 20.0 + distance,
                y_meters: 30.0,
            },
            pressure: 0.2,
        });
        input.control_roll = 0.0;
        let result = resolve_carry(input).unwrap();
        assert_eq!(result.outcome, expected, "distance {distance}");
        if expected == CarryOutcome::Retained {
            assert_eq!(result.success_probability, 1.0);
        } else {
            assert!(result.success_probability < 1.0);
        }
    }

    // A defender close to the target but outside the start-position radius
    // is not retroactively engaged by the carrier's movement.
    let mut target_near_defender = base_input(&carrier);
    target_near_defender.target_position = Coordinates {
        x_meters: 23.0,
        y_meters: 30.0,
    };
    target_near_defender.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 23.1,
            y_meters: 30.0,
        },
        pressure: 1.0,
    });
    target_near_defender.control_roll = 0.999;
    let result = resolve_carry(target_near_defender).unwrap();
    assert_eq!(result.outcome, CarryOutcome::Retained);
    assert_eq!(result.success_probability, 1.0);
}

#[test]
fn dribble_probability_is_monotonic_for_each_modelled_skill_and_pressure() {
    let mut carrier_low = player(1, 5);
    let mut carrier_high = carrier_low.clone();
    carrier_low.attributes.dribbling = 5;
    carrier_high.attributes.dribbling = 20;
    let defender = player(2, 10);
    let mut input = base_input(&carrier_low);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let low_skill = resolve_carry(input).unwrap().success_probability;
    input.carrier = &carrier_high;
    let high_skill = resolve_carry(input).unwrap().success_probability;
    assert!(high_skill > low_skill);

    let mut weak_defender = player(3, 5);
    let mut strong_tackler = weak_defender.clone();
    strong_tackler.attributes.tackling = 20;
    input.carrier = &carrier_low;
    input.defender = Some(DefenderInput {
        player: &weak_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let weak_tackle_probability = resolve_carry(input).unwrap().success_probability;
    input.defender = Some(DefenderInput {
        player: &strong_tackler,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let strong_tackle_probability = resolve_carry(input).unwrap().success_probability;
    assert!(weak_tackle_probability > strong_tackle_probability);

    input.defender = Some(DefenderInput {
        player: &weak_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.0,
    });
    let no_pressure_probability = resolve_carry(input).unwrap().success_probability;
    input.defender = Some(DefenderInput {
        player: &weak_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 1.0,
    });
    let max_pressure_probability = resolve_carry(input).unwrap().success_probability;
    assert!(no_pressure_probability > max_pressure_probability);
    let mut strong_defender = weak_defender.clone();
    strong_defender.attributes.strength = 20;
    input.defender = Some(DefenderInput {
        player: &strong_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let strong_probability = resolve_carry(input).unwrap().success_probability;
    let mut weak_strength_defender = weak_defender.clone();
    weak_strength_defender.attributes.strength = 1;
    input.defender = Some(DefenderInput {
        player: &weak_strength_defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let weak_probability = resolve_carry(input).unwrap().success_probability;
    assert!(weak_probability > strong_probability);
}

#[test]
fn explicit_roll_thresholds_are_strict_and_contest_cutoff_is_inclusive_on_loose_side() {
    let carrier = player(1, 5);
    let defender = player(2, 10);
    let mut input = base_input(&carrier);
    input.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: 30.0,
        },
        pressure: 0.2,
    });
    let probability = resolve_carry(input).unwrap().success_probability;

    input.control_roll = probability - f32::EPSILON;
    assert_eq!(
        resolve_carry(input).unwrap().outcome,
        CarryOutcome::DribbledPast
    );
    input.control_roll = probability;
    input.contest_roll = 0.749_999;
    assert_eq!(
        resolve_carry(input).unwrap().outcome,
        CarryOutcome::Dispossessed
    );
    input.contest_roll = 0.75;
    assert_eq!(
        resolve_carry(input).unwrap().outcome,
        CarryOutcome::LooseBall
    );
}

#[test]
fn every_outcome_returns_finite_in_bounds_player_and_ball_positions() {
    let carrier = player(1, 5);
    let defender = player(2, 20);
    let defender_position = Coordinates {
        x_meters: 22.0,
        y_meters: 31.0,
    };
    let cases = [
        (None, 0.0, 0.0, CarryOutcome::Retained),
        (Some(0.2), 0.0, 0.0, CarryOutcome::DribbledPast),
        (Some(1.0), 0.999, 0.5, CarryOutcome::Dispossessed),
        (Some(1.0), 0.999, 0.75, CarryOutcome::LooseBall),
    ];
    for (pressure, control_roll, contest_roll, expected) in cases {
        let mut input = base_input(&carrier);
        input.start_position = Coordinates {
            x_meters: 20.0,
            y_meters: 30.0,
        };
        input.target_position = Coordinates {
            x_meters: 25.0,
            y_meters: 35.0,
        };
        input.defender = pressure.map(|pressure| DefenderInput {
            player: &defender,
            position: defender_position,
            pressure,
        });
        input.control_roll = control_roll;
        input.contest_roll = contest_roll;
        let result = resolve_carry(input).unwrap();
        assert_eq!(result.outcome, expected);
        assert_position_in_bounds(result.player_position);
        assert_position_in_bounds(result.ball_position);
        assert!(result.distance_moved_meters.is_finite());
        assert!(result.success_probability.is_finite());
        if matches!(
            expected,
            CarryOutcome::Retained | CarryOutcome::DribbledPast
        ) {
            assert_eq!(result.ball_position, result.player_position);
        }
        if expected == CarryOutcome::Dispossessed {
            assert_eq!(result.ball_position, defender_position);
        }
    }
}

#[test]
fn duration_pressure_and_roll_validation_cover_non_finite_and_extreme_values() {
    let carrier = player(1, 5);
    for duration in [-1.0, 0.0, f32::NAN, f32::INFINITY, 30.001] {
        let mut input = base_input(&carrier);
        input.duration_seconds = duration;
        assert_eq!(resolve_carry(input), Err(CarryError::InvalidDuration));
    }
    for roll in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.001, 1.0] {
        let mut input = base_input(&carrier);
        input.control_roll = roll;
        assert_eq!(
            resolve_carry(input),
            Err(CarryError::InvalidProbabilityInput)
        );
    }

    let defender = player(2, 10);
    for pressure in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.001, 1.001] {
        let mut input = base_input(&carrier);
        input.defender = Some(DefenderInput {
            player: &defender,
            position: Coordinates {
                x_meters: 22.0,
                y_meters: 30.0,
            },
            pressure,
        });
        assert_eq!(resolve_carry(input), Err(CarryError::InvalidPressure));
    }
}

#[test]
fn diagonal_corner_to_corner_movement_is_finite_and_capped_at_target() {
    let carrier = player(1, 5);
    let mut input = base_input(&carrier);
    input.start_position = Coordinates {
        x_meters: 0.0,
        y_meters: 0.0,
    };
    input.target_position = Coordinates {
        x_meters: 105.0,
        y_meters: 68.0,
    };
    input.duration_seconds = 30.0;
    let result = resolve_carry(input).unwrap();
    assert_eq!(result.player_position, input.target_position);
    assert_position_in_bounds(result.player_position);
    assert_position_in_bounds(result.ball_position);
    assert!(result.distance_moved_meters.is_finite());
    assert!((result.distance_moved_meters - 105.0_f32.hypot(68.0)).abs() < 0.001);
}

#[test]
fn invalid_players_coordinates_and_contest_rolls_are_rejected() {
    let mut carrier = player(1, 5);
    carrier.attributes.dribbling = 0;
    assert_eq!(
        resolve_carry(base_input(&carrier)),
        Err(CarryError::InvalidCarrier)
    );

    let valid_carrier = player(2, 5);
    for invalid_coordinate in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.001, 105.001] {
        let mut input = base_input(&valid_carrier);
        input.start_position.x_meters = invalid_coordinate;
        assert_eq!(resolve_carry(input), Err(CarryError::InvalidPosition));
    }

    let defender = player(3, 10);
    let mut invalid_defender_position = base_input(&valid_carrier);
    invalid_defender_position.defender = Some(DefenderInput {
        player: &defender,
        position: Coordinates {
            x_meters: 22.0,
            y_meters: f32::INFINITY,
        },
        pressure: 0.5,
    });
    assert_eq!(
        resolve_carry(invalid_defender_position),
        Err(CarryError::InvalidPosition)
    );

    for contest_roll in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.001, 1.0] {
        let mut input = base_input(&valid_carrier);
        input.contest_roll = contest_roll;
        assert_eq!(
            resolve_carry(input),
            Err(CarryError::InvalidProbabilityInput)
        );
    }
}

#[test]
fn every_probability_attribute_has_the_documented_direction_of_effect() {
    let baseline = player(1, 5);
    let defender = player(2, 10);
    let probability = |carrier: &Player, style: CarryStyle| {
        let mut input = base_input(carrier);
        input.style = style;
        input.defender = Some(DefenderInput {
            player: &defender,
            position: Coordinates {
                x_meters: 22.0,
                y_meters: 30.0,
            },
            pressure: 0.2,
        });
        resolve_carry(input).unwrap().success_probability
    };
    let base_probability = probability(&baseline, CarryStyle::Normal);

    for (attribute, label) in [
        ("technique", "technique"),
        ("decisions", "decisions"),
        ("pace", "pace"),
        ("acceleration", "acceleration"),
    ] {
        let mut improved = baseline.clone();
        match attribute {
            "technique" => improved.attributes.technique = 20,
            "decisions" => improved.attributes.decisions = 20,
            "pace" => improved.attributes.pace = 20,
            "acceleration" => improved.attributes.acceleration = 20,
            _ => unreachable!(),
        }
        assert!(
            probability(&improved, CarryStyle::Normal) > base_probability,
            "increasing {label} should increase dribble success probability"
        );
    }

    let mut better_condition = baseline.clone();
    better_condition.condition = 100;
    assert!(probability(&better_condition, CarryStyle::Normal) > base_probability);
    assert!(probability(&baseline, CarryStyle::Sprint) < base_probability);
}

#[test]
fn movement_distance_increases_with_duration_pace_acceleration_and_condition() {
    let baseline = player(1, 5);
    let mut short = base_input(&baseline);
    short.duration_seconds = 0.5;
    let short_distance = resolve_carry(short).unwrap().distance_moved_meters;

    let mut longer = short;
    longer.duration_seconds = 1.0;
    let longer_distance = resolve_carry(longer).unwrap().distance_moved_meters;
    assert!(longer_distance > short_distance);

    let mut faster_player = baseline.clone();
    faster_player.attributes.pace = 20;
    faster_player.attributes.acceleration = 20;
    let mut faster_input = base_input(&faster_player);
    faster_input.duration_seconds = 0.5;
    let faster_distance = resolve_carry(faster_input).unwrap().distance_moved_meters;
    assert!(faster_distance > short_distance);

    let mut fitter_player = baseline.clone();
    fitter_player.condition = 100;
    let mut fitter_input = base_input(&fitter_player);
    fitter_input.duration_seconds = 0.5;
    let fitter_distance = resolve_carry(fitter_input).unwrap().distance_moved_meters;
    assert!(fitter_distance > short_distance);
}
