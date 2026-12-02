use touchline_match_engine::Coordinates;

mod domain {
    pub mod event {
        pub use touchline_match_engine::Coordinates;
    }
}

#[path = "../src/domain/pitch.rs"]
mod pitch;

use pitch::{
    attacking_progress, distance_between, distance_to_goal, is_in_goal_area,
    is_in_penalty_area, is_valid_coordinate, zone_at, AttackingDirection, PitchLane,
    PitchThird, PITCH_LENGTH_METERS, PITCH_WIDTH_METERS,
};

fn point(x_meters: f32, y_meters: f32) -> Coordinates {
    Coordinates { x_meters, y_meters }
}

#[test]
fn accepts_inclusive_pitch_boundaries() {
    assert!(is_valid_coordinate(point(0.0, 0.0)));
    assert!(is_valid_coordinate(point(PITCH_LENGTH_METERS, PITCH_WIDTH_METERS)));
    assert!(!is_valid_coordinate(point(-0.01, 20.0)));
    assert!(!is_valid_coordinate(point(50.0, PITCH_WIDTH_METERS + 0.01)));
}

#[test]
fn rejects_non_finite_coordinates() {
    assert!(!is_valid_coordinate(point(f32::NAN, 10.0)));
    assert!(!is_valid_coordinate(point(10.0, f32::INFINITY)));
}

#[test]
fn calculates_euclidean_distance_in_metres() {
    assert_eq!(distance_between(point(0.0, 0.0), point(3.0, 4.0)), 5.0);
}

#[test]
fn measures_distance_to_the_correct_goal() {
    let centre = point(52.5, 34.0);
    assert_eq!(
        distance_to_goal(centre, AttackingDirection::LeftToRight),
        52.5
    );
    assert_eq!(
        distance_to_goal(centre, AttackingDirection::RightToLeft),
        52.5
    );
    assert_eq!(
        distance_to_goal(point(105.0, 34.0), AttackingDirection::LeftToRight),
        0.0
    );
}

#[test]
fn classifies_all_nine_zones_and_rejects_outside_points() {
    assert_eq!(
        zone_at(point(10.0, 10.0)).unwrap(),
        pitch::PitchZone {
            third: PitchThird::Defensive,
            lane: PitchLane::Bottom
        }
    );
    assert_eq!(
        zone_at(point(52.5, 34.0)).unwrap(),
        pitch::PitchZone {
            third: PitchThird::Middle,
            lane: PitchLane::Centre
        }
    );
    assert_eq!(
        zone_at(point(100.0, 60.0)).unwrap(),
        pitch::PitchZone {
            third: PitchThird::Attacking,
            lane: PitchLane::Top
        }
    );
    assert!(zone_at(point(106.0, 34.0)).is_none());
}

#[test]
fn penalty_and_goal_areas_include_their_boundaries() {
    assert!(is_in_penalty_area(point(16.5, 34.0)));
    assert!(is_in_penalty_area(point(88.5, 34.0)));
    assert!(!is_in_penalty_area(point(52.5, 34.0)));

    assert!(is_in_goal_area(point(5.5, 34.0)));
    assert!(is_in_goal_area(point(99.5, 34.0)));
    assert!(!is_in_goal_area(point(20.0, 34.0)));
}

#[test]
fn attacking_progress_respects_both_directions() {
    assert_eq!(
        attacking_progress(point(20.0, 34.0), AttackingDirection::LeftToRight),
        Some(20.0)
    );
    assert_eq!(
        attacking_progress(point(20.0, 34.0), AttackingDirection::RightToLeft),
        Some(85.0)
    );
    assert_eq!(
        attacking_progress(point(-1.0, 34.0), AttackingDirection::LeftToRight),
        None
    );
}


#[test]
fn assigns_every_longitudinal_and_lateral_dividing_line_to_increasing_side() {
    let x_boundary_cases = [
        (35.0, PitchThird::Middle),
        (70.0, PitchThird::Attacking),
    ];
    for (x, expected) in x_boundary_cases {
        let zone = zone_at(point(x, 34.0)).unwrap();
        assert_eq!(zone.third, expected, "unexpected third at x={x}");
    }

    let y_boundary_cases = [
        (68.0 / 3.0, PitchLane::Centre),
        (136.0 / 3.0, PitchLane::Top),
    ];
    for (y, expected) in y_boundary_cases {
        let zone = zone_at(point(52.5, y)).unwrap();
        assert_eq!(zone.lane, expected, "unexpected lane at y={y}");
    }

    // Values immediately below each dividing line remain on the lower side.
    assert_eq!(
        zone_at(point(f32::from_bits(35.0_f32.to_bits() - 1), 34.0))
            .unwrap()
            .third,
        PitchThird::Defensive
    );
    assert_eq!(
        zone_at(point(f32::from_bits(70.0_f32.to_bits() - 1), 34.0))
            .unwrap()
            .third,
        PitchThird::Middle
    );
    assert_eq!(
        zone_at(point(52.5, f32::from_bits((68.0_f32 / 3.0).to_bits() - 1)))
            .unwrap()
            .lane,
        PitchLane::Bottom
    );
    assert_eq!(
        zone_at(point(52.5, f32::from_bits((136.0_f32 / 3.0).to_bits() - 1)))
            .unwrap()
            .lane,
        PitchLane::Centre
    );
}

#[test]
fn all_four_pitch_corners_are_valid_and_classified_in_outer_zones() {
    let corners = [
        (point(0.0, 0.0), PitchThird::Defensive, PitchLane::Bottom),
        (point(0.0, 68.0), PitchThird::Defensive, PitchLane::Top),
        (point(105.0, 0.0), PitchThird::Attacking, PitchLane::Bottom),
        (point(105.0, 68.0), PitchThird::Attacking, PitchLane::Top),
    ];

    for (corner, expected_third, expected_lane) in corners {
        assert!(is_valid_coordinate(corner));
        let zone = zone_at(corner).unwrap();
        assert_eq!(zone.third, expected_third);
        assert_eq!(zone.lane, expected_lane);
    }
}

#[test]
fn both_penalty_areas_include_both_lateral_boundaries() {
    let lower_boundary = 34.0 - 40.32 / 2.0;
    let upper_boundary = 34.0 + 40.32 / 2.0;
    let left_outer_edge = 16.5;
    let right_inner_edge = 105.0 - 16.5;

    for x in [0.0, left_outer_edge] {
        assert!(is_in_penalty_area(point(x, lower_boundary)));
        assert!(is_in_penalty_area(point(x, upper_boundary)));
        assert!(!is_in_penalty_area(point(x, lower_boundary - 0.01)));
        assert!(!is_in_penalty_area(point(x, upper_boundary + 0.01)));
    }
    for x in [right_inner_edge, 105.0] {
        assert!(is_in_penalty_area(point(x, lower_boundary)));
        assert!(is_in_penalty_area(point(x, upper_boundary)));
        assert!(!is_in_penalty_area(point(x, lower_boundary - 0.01)));
        assert!(!is_in_penalty_area(point(x, upper_boundary + 0.01)));
    }
}

#[test]
fn attacking_progress_is_symmetric_for_mirrored_coordinates() {
    for x in [0.0, 1.0, 16.5, 35.0, 52.5, 70.0, 88.5, 104.0, 105.0] {
        let left_to_right = attacking_progress(
            point(x, 34.0),
            AttackingDirection::LeftToRight,
        )
        .unwrap();
        let right_to_left = attacking_progress(
            point(105.0 - x, 34.0),
            AttackingDirection::RightToLeft,
        )
        .unwrap();
        assert_eq!(left_to_right, right_to_left, "symmetry failed at x={x}");
    }
}


fn next_up(value: f32) -> f32 {
    assert!(value.is_finite() && value >= 0.0);
    f32::from_bits(value.to_bits() + 1)
}

fn next_down(value: f32) -> f32 {
    assert!(value.is_finite() && value > 0.0);
    f32::from_bits(value.to_bits() - 1)
}

#[test]
fn validates_every_pitch_edge_and_immediate_neighbours() {
    for y in [0.0, 34.0, 68.0] {
        assert!(is_valid_coordinate(point(0.0, y)));
        assert!(is_valid_coordinate(point(105.0, y)));
        assert!(!is_valid_coordinate(point(-f32::EPSILON, y)));
        assert!(!is_valid_coordinate(point(next_up(105.0), y)));
    }
    for x in [0.0, 52.5, 105.0] {
        assert!(is_valid_coordinate(point(x, 0.0)));
        assert!(is_valid_coordinate(point(x, 68.0)));
        assert!(!is_valid_coordinate(point(x, -f32::EPSILON)));
        assert!(!is_valid_coordinate(point(x, next_up(68.0))));
    }

    // The adjacent representable values on the interior side are accepted.
    assert!(is_valid_coordinate(point(next_up(0.0), 34.0)));
    assert!(is_valid_coordinate(point(next_down(105.0), 34.0)));
    assert!(is_valid_coordinate(point(52.5, next_up(0.0))));
    assert!(is_valid_coordinate(point(52.5, next_down(68.0))));
}

#[test]
fn rejects_all_non_finite_and_extreme_out_of_range_coordinates() {
    for invalid in [
        point(f32::NAN, 0.0),
        point(0.0, f32::NAN),
        point(f32::INFINITY, 34.0),
        point(f32::NEG_INFINITY, 34.0),
        point(52.5, f32::INFINITY),
        point(52.5, f32::NEG_INFINITY),
        point(f32::MAX, 34.0),
        point(f32::MIN, 34.0),
        point(52.5, f32::MAX),
        point(52.5, f32::MIN),
        point(-1.0, -1.0),
    ] {
        assert!(!is_valid_coordinate(invalid), "accepted {invalid:?}");
        assert!(zone_at(invalid).is_none());
        assert!(!is_in_penalty_area(invalid));
        assert!(!is_in_goal_area(invalid));
        assert!(attacking_progress(invalid, AttackingDirection::LeftToRight).is_none());
        assert!(attacking_progress(invalid, AttackingDirection::RightToLeft).is_none());
    }
}

#[test]
fn classifies_zone_lines_and_both_adjacent_floats() {
    let x_lines = [
        (35.0, PitchThird::Defensive, PitchThird::Middle),
        (70.0, PitchThird::Middle, PitchThird::Attacking),
    ];
    for (line, below, at_or_above) in x_lines {
        assert_eq!(zone_at(point(next_down(line), 34.0)).unwrap().third, below);
        assert_eq!(zone_at(point(line, 34.0)).unwrap().third, at_or_above);
        assert_eq!(zone_at(point(next_up(line), 34.0)).unwrap().third, at_or_above);
    }

    let y_lines = [
        (68.0 / 3.0, PitchLane::Bottom, PitchLane::Centre),
        (136.0 / 3.0, PitchLane::Centre, PitchLane::Top),
    ];
    for (line, below, at_or_above) in y_lines {
        assert_eq!(zone_at(point(52.5, next_down(line))).unwrap().lane, below);
        assert_eq!(zone_at(point(52.5, line)).unwrap().lane, at_or_above);
        assert_eq!(zone_at(point(52.5, next_up(line))).unwrap().lane, at_or_above);
    }
}

#[test]
fn penalty_area_depth_and_lateral_edges_are_inclusive_on_both_ends() {
    let lower_y = 34.0 - 40.32 / 2.0;
    let upper_y = 34.0 + 40.32 / 2.0;
    for (goal_x, depth_x) in [(0.0, 16.5), (105.0, 88.5)] {
        for x in [goal_x, depth_x] {
            for y in [lower_y, upper_y] {
                assert!(is_in_penalty_area(point(x, y)), "boundary ({x}, {y})");
            }
        }
        assert!(!is_in_penalty_area(point(next_up(depth_x), 34.0)));
        assert!(!is_in_penalty_area(point(depth_x, next_down(lower_y))));
        assert!(!is_in_penalty_area(point(depth_x, next_up(upper_y))));
    }
}

#[test]
fn goal_area_depth_and_lateral_edges_are_inclusive() {
    let lower_y = 34.0 - 18.32 / 2.0;
    let upper_y = 34.0 + 18.32 / 2.0;
    for (goal_x, depth_x) in [(0.0, 5.5), (105.0, 99.5)] {
        for x in [goal_x, depth_x] {
            assert!(is_in_goal_area(point(x, lower_y)));
            assert!(is_in_goal_area(point(x, upper_y)));
        }
        assert!(!is_in_goal_area(point(next_up(depth_x), 34.0)));
        assert!(!is_in_goal_area(point(depth_x, next_down(lower_y))));
        assert!(!is_in_goal_area(point(depth_x, next_up(upper_y))));
    }
}

#[test]
fn distance_is_symmetric_zero_safe_and_correct_for_pitch_extremes() {
    let a = point(0.0, 0.0);
    let b = point(105.0, 68.0);
    let expected = 105.0_f32.hypot(68.0);
    assert_eq!(distance_between(a, a), 0.0);
    assert_eq!(distance_between(a, b), expected);
    assert_eq!(distance_between(b, a), expected);
    assert_eq!(distance_between(point(10.0, 20.0), point(13.0, 24.0)), 5.0);
    assert_eq!(distance_between(point(0.0, 0.0), point(3.0, 4.0)), 5.0);
}

#[test]
fn distance_to_goal_uses_goal_centres_and_exact_pitch_extremes() {
    for direction in [AttackingDirection::LeftToRight, AttackingDirection::RightToLeft] {
        let goal_x = match direction {
            AttackingDirection::LeftToRight => 105.0,
            AttackingDirection::RightToLeft => 0.0,
        };
        assert_eq!(distance_to_goal(point(goal_x, 34.0), direction), 0.0);
        let post_distance = distance_to_goal(point(goal_x, 34.0 - 3.66), direction);
        assert!((post_distance - 3.66).abs() < 0.0001);
        assert_eq!(distance_to_goal(point(52.5, 34.0), direction), 52.5);
        assert_eq!(
            distance_to_goal(point(if goal_x == 105.0 { 0.0 } else { 105.0 }, 34.0), direction),
            105.0
        );
    }
    assert_eq!(
        distance_to_goal(point(0.0, 0.0), AttackingDirection::RightToLeft),
        34.0
    );
}

#[test]
fn distance_functions_have_explicit_non_finite_and_overflow_behaviour() {
    assert!(distance_between(point(f32::NAN, 0.0), point(0.0, 0.0)).is_nan());
    assert!(distance_between(point(f32::INFINITY, 0.0), point(0.0, 0.0)).is_infinite());
    assert!(distance_between(point(f32::MAX, 0.0), point(f32::MIN, 0.0)).is_infinite());
    assert!(distance_to_goal(point(f32::NAN, 34.0), AttackingDirection::LeftToRight).is_nan());
}

#[test]
fn attacking_progress_is_bounded_and_directionally_mirrored_at_edges() {
    for x in [0.0, 105.0] {
        assert_eq!(
            attacking_progress(point(x, 0.0), AttackingDirection::LeftToRight),
            Some(x)
        );
        assert_eq!(
            attacking_progress(point(x, 68.0), AttackingDirection::RightToLeft),
            Some(105.0 - x)
        );
    }
    for x in [0.0, 1.0, 35.0, 52.5, 70.0, 104.0, 105.0] {
        let forward = attacking_progress(point(x, 17.0), AttackingDirection::LeftToRight).unwrap();
        let reverse = attacking_progress(point(105.0 - x, 51.0), AttackingDirection::RightToLeft).unwrap();
        assert_eq!(forward, reverse);
        assert!((0.0..=105.0).contains(&forward));
    }
}


fn next_up(value: f32) -> f32 {
    if value == 0.0 {
        f32::from_bits(1)
    } else if value.is_sign_positive() {
        f32::from_bits(value.to_bits() + 1)
    } else {
        f32::from_bits(value.to_bits() - 1)
    }
}

fn next_down(value: f32) -> f32 {
    if value == 0.0 {
        -f32::from_bits(1)
    } else if value.is_sign_positive() {
        f32::from_bits(value.to_bits() - 1)
    } else {
        f32::from_bits(value.to_bits() + 1)
    }
}

#[test]
fn validates_each_edge_just_inside_and_just_outside() {
    let mid_x = PITCH_LENGTH_METERS / 2.0;
    let mid_y = PITCH_WIDTH_METERS / 2.0;
    let cases = [
        (point(0.0, mid_y), true, "left edge"),
        (point(PITCH_LENGTH_METERS, mid_y), true, "right edge"),
        (point(mid_x, 0.0), true, "bottom edge"),
        (point(mid_x, PITCH_WIDTH_METERS), true, "top edge"),
        (point(next_up(0.0), mid_y), true, "inside left"),
        (point(next_down(PITCH_LENGTH_METERS), mid_y), true, "inside right"),
        (point(mid_x, next_up(0.0)), true, "inside bottom"),
        (point(mid_x, next_down(PITCH_WIDTH_METERS)), true, "inside top"),
        (point(next_down(0.0), mid_y), false, "outside left"),
        (point(next_up(PITCH_LENGTH_METERS), mid_y), false, "outside right"),
        (point(mid_x, next_down(0.0)), false, "outside bottom"),
        (point(mid_x, next_up(PITCH_WIDTH_METERS)), false, "outside top"),
    ];
    for (coordinate, expected, label) in cases {
        assert_eq!(is_valid_coordinate(coordinate), expected, "{label}");
    }
}

#[test]
fn rejects_negative_non_finite_and_extreme_finite_coordinates() {
    let invalid = [
        point(-1.0, 0.0),
        point(0.0, -1.0),
        point(f32::NAN, 34.0),
        point(52.5, f32::NAN),
        point(f32::INFINITY, 34.0),
        point(52.5, f32::NEG_INFINITY),
        point(f32::NEG_INFINITY, f32::INFINITY),
        point(f32::MAX, 34.0),
        point(52.5, f32::MAX),
        point(-f32::MAX, -f32::MAX),
    ];
    for coordinate in invalid {
        assert!(!is_valid_coordinate(coordinate), "accepted {coordinate:?}");
        assert!(zone_at(coordinate).is_none());
        assert!(!is_in_penalty_area(coordinate));
        assert!(!is_in_goal_area(coordinate));
        assert!(attacking_progress(coordinate, AttackingDirection::LeftToRight).is_none());
    }
}

#[test]
fn zone_dividing_lines_are_stable_on_both_sides() {
    for (boundary, lower, upper) in [
        (35.0, PitchThird::Defensive, PitchThird::Middle),
        (70.0, PitchThird::Middle, PitchThird::Attacking),
    ] {
        assert_eq!(zone_at(point(next_down(boundary), 34.0)).unwrap().third, lower);
        assert_eq!(zone_at(point(boundary, 34.0)).unwrap().third, upper);
        assert_eq!(zone_at(point(next_up(boundary), 34.0)).unwrap().third, upper);
    }
    for (boundary, lower, upper) in [
        (68.0 / 3.0, PitchLane::Bottom, PitchLane::Centre),
        (136.0 / 3.0, PitchLane::Centre, PitchLane::Top),
    ] {
        assert_eq!(zone_at(point(52.5, next_down(boundary))).unwrap().lane, lower);
        assert_eq!(zone_at(point(52.5, boundary)).unwrap().lane, upper);
        assert_eq!(zone_at(point(52.5, next_up(boundary))).unwrap().lane, upper);
    }
}

#[test]
fn goal_area_includes_exact_depth_and_lateral_boundaries_only() {
    let half_width = 18.32_f32 / 2.0;
    let lower = 34.0 - half_width;
    let upper = 34.0 + half_width;
    for (x, outside_x) in [(5.5, next_up(5.5)), (99.5, next_down(99.5))] {
        assert!(is_in_goal_area(point(x, lower)));
        assert!(is_in_goal_area(point(x, upper)));
        assert!(!is_in_goal_area(point(x, next_down(lower))));
        assert!(!is_in_goal_area(point(x, next_up(upper))));
        assert!(!is_in_goal_area(point(outside_x, 34.0)));
    }
}

#[test]
fn penalty_area_includes_exact_depth_and_lateral_boundaries_only() {
    let half_width = 40.32_f32 / 2.0;
    let lower = 34.0 - half_width;
    let upper = 34.0 + half_width;
    for (x, outside_x) in [(16.5, next_up(16.5)), (88.5, next_down(88.5))] {
        assert!(is_in_penalty_area(point(x, lower)));
        assert!(is_in_penalty_area(point(x, upper)));
        assert!(!is_in_penalty_area(point(x, next_down(lower))));
        assert!(!is_in_penalty_area(point(x, next_up(upper))));
        assert!(!is_in_penalty_area(point(outside_x, 34.0)));
    }
}

#[test]
fn goal_distance_is_exact_at_centres_and_symmetric_for_both_ends() {
    assert_eq!(
        distance_to_goal(point(105.0, 34.0), AttackingDirection::LeftToRight),
        0.0
    );
    assert_eq!(
        distance_to_goal(point(0.0, 34.0), AttackingDirection::RightToLeft),
        0.0
    );
    assert_eq!(
        distance_to_goal(point(94.0, 34.0), AttackingDirection::LeftToRight),
        11.0
    );
    assert_eq!(
        distance_to_goal(point(11.0, 34.0), AttackingDirection::RightToLeft),
        11.0
    );
    let diagonal = distance_to_goal(point(94.0, 37.0), AttackingDirection::LeftToRight);
    assert!((diagonal - 130.0_f32.sqrt()).abs() < 1e-5);
    assert_eq!(
        distance_to_goal(point(20.0, 34.0), AttackingDirection::LeftToRight),
        distance_to_goal(point(85.0, 34.0), AttackingDirection::RightToLeft)
    );
}

#[test]
fn distance_is_symmetric_zero_safe_and_correct_at_pitch_extremes() {
    let a = point(0.0, 0.0);
    let b = point(105.0, 68.0);
    assert_eq!(distance_between(a, a), 0.0);
    assert_eq!(distance_between(a, b), distance_between(b, a));
    assert!((distance_between(a, b) - 105.0_f32.hypot(68.0)).abs() < 1e-5);
    assert_eq!(distance_between(point(1.0, 1.0), point(1.0, 1.0)), 0.0);
    assert_eq!(distance_between(point(0.0, 0.0), point(3.0, 4.0)), 5.0);
}

#[test]
fn geometric_distance_helpers_explicitly_accept_out_of_pitch_points() {
    // These helpers measure geometry, not gameplay-coordinate validity.
    // The finite result is intentional; callers needing on-pitch input validate
    // separately with is_valid_coordinate.
    let outside = point(-3.0, 34.0);
    assert!(!is_valid_coordinate(outside));
    assert_eq!(distance_between(outside, point(0.0, 34.0)), 3.0);
    assert_eq!(
        distance_to_goal(outside, AttackingDirection::RightToLeft),
        3.0
    );
    assert!(distance_between(point(f32::NAN, 0.0), point(0.0, 0.0)).is_nan());
    assert!(distance_to_goal(point(f32::INFINITY, 0.0), AttackingDirection::LeftToRight).is_infinite());
}

#[test]
fn attacking_progress_has_goal_line_bounds_and_ignores_lateral_position() {
    for y in [0.0, 34.0, 68.0] {
        assert_eq!(
            attacking_progress(point(0.0, y), AttackingDirection::LeftToRight),
            Some(0.0)
        );
        assert_eq!(
            attacking_progress(point(105.0, y), AttackingDirection::LeftToRight),
            Some(105.0)
        );
        assert_eq!(
            attacking_progress(point(105.0, y), AttackingDirection::RightToLeft),
            Some(0.0)
        );
        assert_eq!(
            attacking_progress(point(0.0, y), AttackingDirection::RightToLeft),
            Some(105.0)
        );
    }
}
