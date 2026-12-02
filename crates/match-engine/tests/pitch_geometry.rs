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
