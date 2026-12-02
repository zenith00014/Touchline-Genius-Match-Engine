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
