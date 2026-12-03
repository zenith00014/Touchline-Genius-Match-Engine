pub use touchline_match_engine::domain;
#[path = "../src/simulation/actions/goalkeeper.rs"]
mod goalkeeper;

use goalkeeper::{
    positioning_quality, resolve_save, GoalkeeperContext, GoalkeeperOutcome, ShotTrajectory,
};
use touchline_match_engine::domain::event::Coordinates;
use touchline_match_engine::domain::model::{Player, PlayerAttributes, PlayerId, PlayerPosition};

fn player() -> Player {
    Player {
        id: PlayerId(1),
        name: "Keeper".to_owned(),
        shirt_number: 1,
        position: PlayerPosition::Goalkeeper,
        attributes: PlayerAttributes {
            goalkeeping: 20,
            handling: 20,
            reflexes: 20,
            positioning: 20,
            decisions: 20,
            ..PlayerAttributes::default()
        },
        condition: 100,
    }
}

fn context() -> GoalkeeperContext {
    GoalkeeperContext {
        position: Coordinates {
            x_meters: 100.0,
            y_meters: 34.0,
        },
        goal_centre: Coordinates {
            x_meters: 105.0,
            y_meters: 34.0,
        },
    }
}

fn shot() -> ShotTrajectory {
    ShotTrajectory {
        origin: Coordinates {
            x_meters: 85.0,
            y_meters: 34.0,
        },
        target: Coordinates {
            x_meters: 105.0,
            y_meters: 34.0,
        },
        speed_mps: 20.0,
        height_m: 1.0,
    }
}

#[test]
fn strong_keeper_catches_central_moderate_shot_on_low_roll() {
    let result = resolve_save(&player(), context(), shot(), 0).unwrap();
    assert_eq!(result.outcome, GoalkeeperOutcome::Catch);
    assert!(result.save_probability_bps > 0);
    assert!(result.reaction_time_s.is_finite());
    assert!(result.rebound_direction.is_none());
}

#[test]
fn high_roll_can_produce_failed_save() {
    let result = resolve_save(&player(), context(), shot(), 9_999).unwrap();
    assert_eq!(result.outcome, GoalkeeperOutcome::FailedSave);
    assert!(result.rebound_direction.is_none());
}

#[test]
fn parry_returns_unit_lateral_rebound_not_incoming_shot_direction() {
    let mut keeper = player();
    keeper.attributes.handling = 1;
    let result = resolve_save(&keeper, context(), shot(), 4_000).unwrap();
    assert_eq!(result.outcome, GoalkeeperOutcome::Parry);
    let rebound = result.rebound_direction.unwrap();
    let magnitude = (rebound.x * rebound.x + rebound.y * rebound.y).sqrt();
    let incoming = shot();
    let incoming_x = incoming.target.x_meters - incoming.origin.x_meters;
    let incoming_y = incoming.target.y_meters - incoming.origin.y_meters;
    let dot = rebound.x * incoming_x + rebound.y * incoming_y;

    assert!((magnitude - 1.0).abs() < 0.001);
    assert!(
        dot.abs() < 0.001,
        "rebound must be perpendicular to incoming path"
    );
    assert!(rebound.x.abs() < 0.001);
    assert!(
        rebound.y > 0.0,
        "centred keeper uses positive perpendicular tie-break"
    );
}

#[test]
fn rebound_side_is_selected_deterministically_from_keeper_offset() {
    let mut keeper = player();
    keeper.attributes.handling = 1;
    let above = GoalkeeperContext {
        position: Coordinates {
            x_meters: 100.0,
            y_meters: 35.0,
        },
        ..context()
    };
    let below = GoalkeeperContext {
        position: Coordinates {
            x_meters: 100.0,
            y_meters: 33.0,
        },
        ..context()
    };
    let above_result = resolve_save(&keeper, above, shot(), 4_000).unwrap();
    let below_result = resolve_save(&keeper, below, shot(), 4_000).unwrap();
    let above_direction = above_result.rebound_direction.unwrap();
    let below_direction = below_result.rebound_direction.unwrap();

    assert!(above_direction.y > 0.0);
    assert!(below_direction.y < 0.0);
    assert_eq!(
        above_result,
        resolve_save(&keeper, above, shot(), 4_000).unwrap()
    );
}

#[test]
fn rejects_invalid_roll_and_non_goalkeeper() {
    assert!(resolve_save(&player(), context(), shot(), 10_000).is_err());
    let mut outfield = player();
    outfield.position = PlayerPosition::Striker;
    assert!(resolve_save(&outfield, context(), shot(), 0).is_err());
}

#[test]
fn rejects_zero_negative_and_non_finite_shot_speeds() {
    for speed in [0.0, -0.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut invalid = shot();
        invalid.speed_mps = speed;
        assert!(
            resolve_save(&player(), context(), invalid, 0).is_err(),
            "speed {speed:?} must be rejected"
        );
    }
}

#[test]
fn accepts_documented_minimum_and_maximum_shot_speeds() {
    for speed in [0.1, 60.0] {
        let mut boundary = shot();
        boundary.speed_mps = speed;
        let result = resolve_save(&player(), context(), boundary, 0).unwrap();
        assert!(result.reaction_time_s.is_finite());
        assert!((0.08..=1.5).contains(&result.reaction_time_s));
        assert!(result.reach_m.is_finite());
        assert!((0.0..=5.0).contains(&result.reach_m));
        assert!((200..=9_700).contains(&result.save_probability_bps));
    }
}

#[test]
fn rejects_invalid_heights_and_shot_coordinates() {
    for height in [-0.1, 10.1, f32::NAN, f32::INFINITY] {
        let mut invalid = shot();
        invalid.height_m = height;
        assert!(resolve_save(&player(), context(), invalid, 0).is_err());
    }

    let mut invalid_origin = shot();
    invalid_origin.origin.x_meters = f32::NAN;
    assert!(resolve_save(&player(), context(), invalid_origin, 0).is_err());

    let mut invalid_target = shot();
    invalid_target.target.x_meters = 999.0;
    assert!(resolve_save(&player(), context(), invalid_target, 0).is_err());

    let mut invalid_context = context();
    invalid_context.position.y_meters = f32::INFINITY;
    assert!(resolve_save(&player(), invalid_context, shot(), 0).is_err());
}

#[test]
fn rejects_degenerate_shot_path() {
    let mut invalid = shot();
    invalid.target = invalid.origin;
    assert!(resolve_save(&player(), context(), invalid, 0).is_err());
}

#[test]
fn positioning_rewards_alignment_with_shot_line() {
    let origin = Coordinates {
        x_meters: 85.0,
        y_meters: 34.0,
    };
    let goal = Coordinates {
        x_meters: 105.0,
        y_meters: 34.0,
    };
    let aligned = Coordinates {
        x_meters: 100.0,
        y_meters: 34.0,
    };
    let wide = Coordinates {
        x_meters: 100.0,
        y_meters: 44.0,
    };
    assert!(positioning_quality(aligned, origin, goal) > positioning_quality(wide, origin, goal));
}

#[test]
fn resolver_outputs_are_finite_and_probability_is_bounded_for_extreme_valid_inputs() {
    let mut fast_high_shot = shot();
    fast_high_shot.speed_mps = 60.0;
    fast_high_shot.height_m = 10.0;
    let result = resolve_save(&player(), context(), fast_high_shot, 5_000).unwrap();

    assert!(result.reaction_time_s.is_finite());
    assert!((0.08..=1.5).contains(&result.reaction_time_s));
    assert!(result.reach_m.is_finite());
    assert!((0.0..=5.0).contains(&result.reach_m));
    assert!((200..=9_700).contains(&result.save_probability_bps));
}

#[test]
fn accepts_goal_mouth_posts_for_both_goals() {
    for (goal_x, keeper_context) in [
        (
            0.0,
            GoalkeeperContext {
                position: Coordinates {
                    x_meters: 5.0,
                    y_meters: 34.0,
                },
                goal_centre: Coordinates {
                    x_meters: 0.0,
                    y_meters: 34.0,
                },
            },
        ),
        (105.0, context()),
    ] {
        for y in [34.0 - 7.32 / 2.0, 34.0 + 7.32 / 2.0] {
            let mut attempt = shot();
            attempt.origin.x_meters = if goal_x == 0.0 { 20.0 } else { 85.0 };
            attempt.target = Coordinates {
                x_meters: goal_x,
                y_meters: y,
            };
            assert!(resolve_save(&player(), keeper_context, attempt, 0).is_ok());
        }
    }
}

#[test]
fn rejects_invalid_goal_centres_and_shot_goal_mismatches() {
    for point in [
        Coordinates {
            x_meters: 52.5,
            y_meters: 34.0,
        },
        Coordinates {
            x_meters: 105.0,
            y_meters: 20.0,
        },
        Coordinates {
            x_meters: 20.0,
            y_meters: 34.0,
        },
    ] {
        let mut invalid = context();
        invalid.goal_centre = point;
        assert!(invalid.validate().is_err());
        assert!(resolve_save(&player(), invalid, shot(), 0).is_err());
    }

    for target in [
        Coordinates {
            x_meters: 105.0,
            y_meters: 34.0 - 7.32 / 2.0 - 0.001,
        },
        Coordinates {
            x_meters: 105.0,
            y_meters: 34.0 + 7.32 / 2.0 + 0.001,
        },
        Coordinates {
            x_meters: 104.0,
            y_meters: 34.0,
        },
        Coordinates {
            x_meters: 0.0,
            y_meters: 34.0,
        },
    ] {
        let mut attempt = shot();
        attempt.target = target;
        assert!(resolve_save(&player(), context(), attempt, 0).is_err());
    }

    let left_context = GoalkeeperContext {
        position: Coordinates {
            x_meters: 5.0,
            y_meters: 34.0,
        },
        goal_centre: Coordinates {
            x_meters: 0.0,
            y_meters: 34.0,
        },
    };
    let left_shot = ShotTrajectory {
        origin: Coordinates {
            x_meters: 20.0,
            y_meters: 34.0,
        },
        target: Coordinates {
            x_meters: 0.0,
            y_meters: 34.0,
        },
        speed_mps: 20.0,
        height_m: 1.0,
    };
    assert!(resolve_save(&player(), left_context, left_shot, 0).is_ok());
}

#[test]
fn public_positioning_quality_handles_invalid_and_degenerate_geometry() {
    let valid_goal = Coordinates {
        x_meters: 105.0,
        y_meters: 34.0,
    };
    let valid_origin = Coordinates {
        x_meters: 85.0,
        y_meters: 34.0,
    };
    let valid_keeper = Coordinates {
        x_meters: 100.0,
        y_meters: 34.0,
    };
    assert_eq!(
        positioning_quality(valid_keeper, valid_origin, valid_origin),
        0.0
    );
    assert_eq!(
        positioning_quality(
            Coordinates {
                x_meters: f32::NAN,
                y_meters: 34.0
            },
            valid_origin,
            valid_goal,
        ),
        0.0
    );
    assert_eq!(
        positioning_quality(
            valid_keeper,
            Coordinates {
                x_meters: f32::INFINITY,
                y_meters: 34.0
            },
            valid_goal,
        ),
        0.0
    );
    assert_eq!(
        positioning_quality(
            valid_keeper,
            valid_origin,
            Coordinates {
                x_meters: f32::NAN,
                y_meters: 34.0
            },
        ),
        0.0
    );
}
