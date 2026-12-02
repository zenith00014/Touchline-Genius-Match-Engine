//! Standard football pitch geometry (all distances are measured in metres).
//!
//! Coordinates use metres: X runs from the left goal line (0 m) to the right
//! goal line (105 m), and Y runs from the bottom touchline (0 m) to the top
//! touchline (68 m). Pitch-coordinate validation includes all four boundary
//! lines. Area membership also includes its marked boundary lines. Zone
//! dividing lines belong to the zone on their increasing-axis side. Attacking
//! progress is measured from a team's own goal toward its target goal, regardless
//! of the fixed world-coordinate direction.

use crate::domain::event::Coordinates;

/// Regulation reference pitch length, in metres.
pub const PITCH_LENGTH_METERS: f32 = 105.0;
/// Regulation reference pitch width, in metres.
pub const PITCH_WIDTH_METERS: f32 = 68.0;
/// Centre-line X coordinate, in metres.
pub const CENTRE_LINE_X_METERS: f32 = PITCH_LENGTH_METERS / 2.0;
/// Centre of either goal, measured along the Y axis.
pub const GOAL_CENTRE_Y_METERS: f32 = PITCH_WIDTH_METERS / 2.0;
/// Standard goal width, in metres.
pub const GOAL_WIDTH_METERS: f32 = 7.32;
/// Standard penalty-area depth, in metres.
pub const PENALTY_AREA_DEPTH_METERS: f32 = 16.5;
/// Standard penalty-area width, in metres.
pub const PENALTY_AREA_WIDTH_METERS: f32 = 40.32;
/// Standard six-yard-box depth, in metres.
pub const GOAL_AREA_DEPTH_METERS: f32 = 5.5;
/// Standard six-yard-box width, in metres.
pub const GOAL_AREA_WIDTH_METERS: f32 = 18.32;
/// Penalty spot distance from the goal line, in metres.
pub const PENALTY_SPOT_DISTANCE_METERS: f32 = 11.0;

/// Direction in which a team is attacking along the pitch X axis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackingDirection {
    /// Attack toward increasing X (the goal at X = 105 m).
    LeftToRight,
    /// Attack toward decreasing X (the goal at X = 0 m).
    RightToLeft,
}

/// Longitudinal third of the pitch, using fixed pitch X rather than team-relative orientation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PitchThird {
    Defensive,
    Middle,
    Attacking,
}

/// Lateral lane of the pitch, using fixed pitch Y.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PitchLane {
    Bottom,
    Centre,
    Top,
}

/// A pitch zone combining one longitudinal third and one lateral lane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PitchZone {
    pub third: PitchThird,
    pub lane: PitchLane,
}

/// Returns whether coordinates are finite and within the inclusive pitch bounds.
pub fn is_valid_coordinate(point: Coordinates) -> bool {
    point.x_meters.is_finite()
        && point.y_meters.is_finite()
        && (0.0..=PITCH_LENGTH_METERS).contains(&point.x_meters)
        && (0.0..=PITCH_WIDTH_METERS).contains(&point.y_meters)
}

/// Euclidean distance between two coordinates, in metres.
///
/// This geometric helper deliberately does not enforce pitch bounds: finite
/// out-of-pitch points are measured normally. Non-finite components propagate
/// to a non-finite result. A mathematical distance larger than `f32::MAX` is
/// represented as infinity. Call [`is_valid_coordinate`] first when a
/// gameplay position must be on the pitch.
pub fn distance_between(a: Coordinates, b: Coordinates) -> f32 {
    (a.x_meters - b.x_meters).hypot(a.y_meters - b.y_meters)
}

/// Distance from a coordinate to the centre of the goal being attacked, in metres.
///
/// Uses the same input policy as [`distance_between`]: points outside the pitch
/// are accepted and can therefore produce an ordinary finite distance. Non-finite
/// inputs propagate to a non-finite result; this function is not a validator.
/// Call [`is_valid_coordinate`] first when an on-pitch position is required.
pub fn distance_to_goal(point: Coordinates, direction: AttackingDirection) -> f32 {
    let goal_x = match direction {
        AttackingDirection::LeftToRight => PITCH_LENGTH_METERS,
        AttackingDirection::RightToLeft => 0.0,
    };
    distance_between(
        point,
        Coordinates {
            x_meters: goal_x,
            y_meters: GOAL_CENTRE_Y_METERS,
        },
    )
}

/// Classifies a valid point into one of nine equal-sized pitch zones.
///
/// Coordinates are in metres and must be finite and within the inclusive
/// pitch rectangle. Dividing lines at X = 35 m and 70 m, and Y = 68/3 m
/// and 136/3 m, belong to the zone on their increasing-axis side. The outer
/// pitch boundaries remain in the outermost zones.
pub fn zone_at(point: Coordinates) -> Option<PitchZone> {
    if !is_valid_coordinate(point) {
        return None;
    }

    let third = if point.x_meters < PITCH_LENGTH_METERS / 3.0 {
        PitchThird::Defensive
    } else if point.x_meters < 2.0 * PITCH_LENGTH_METERS / 3.0 {
        PitchThird::Middle
    } else {
        PitchThird::Attacking
    };

    let lane = if point.y_meters < PITCH_WIDTH_METERS / 3.0 {
        PitchLane::Bottom
    } else if point.y_meters < 2.0 * PITCH_WIDTH_METERS / 3.0 {
        PitchLane::Centre
    } else {
        PitchLane::Top
    };

    Some(PitchZone { third, lane })
}

/// Returns true when a point lies inside either penalty area (boundary inclusive).
///
/// Coordinates are in metres. Both the goal-line edge, the 16.5 m depth
/// edge, and both lateral edges are included. Non-finite or out-of-pitch
/// coordinates return `false`.
pub fn is_in_penalty_area(point: Coordinates) -> bool {
    if !is_valid_coordinate(point) {
        return false;
    }
    let half_width = PENALTY_AREA_WIDTH_METERS / 2.0;
    let in_y = (GOAL_CENTRE_Y_METERS - half_width..=GOAL_CENTRE_Y_METERS + half_width)
        .contains(&point.y_meters);
    let left = point.x_meters <= PENALTY_AREA_DEPTH_METERS;
    let right = point.x_meters >= PITCH_LENGTH_METERS - PENALTY_AREA_DEPTH_METERS;
    in_y && (left || right)
}

/// Returns true when a point lies inside either six-yard box (boundary inclusive).
///
/// Coordinates are in metres. Both the goal-line edge, the 5.5 m depth edge,
/// and both lateral edges are included. Non-finite or out-of-pitch coordinates
/// return `false`.
pub fn is_in_goal_area(point: Coordinates) -> bool {
    if !is_valid_coordinate(point) {
        return false;
    }
    let half_width = GOAL_AREA_WIDTH_METERS / 2.0;
    let in_y = (GOAL_CENTRE_Y_METERS - half_width..=GOAL_CENTRE_Y_METERS + half_width)
        .contains(&point.y_meters);
    in_y
        && (point.x_meters <= GOAL_AREA_DEPTH_METERS
            || point.x_meters >= PITCH_LENGTH_METERS - GOAL_AREA_DEPTH_METERS)
}

/// Returns attacking-direction-adjusted longitudinal progress in metres, in `[0, 105]`.
///
/// `LeftToRight` measures progress as X; `RightToLeft` measures it as
/// `105 - X`. Y does not affect progress. Invalid or non-finite coordinates
/// return `None`.
pub fn attacking_progress(point: Coordinates, direction: AttackingDirection) -> Option<f32> {
    if !is_valid_coordinate(point) {
        return None;
    }
    Some(match direction {
        AttackingDirection::LeftToRight => point.x_meters,
        AttackingDirection::RightToLeft => PITCH_LENGTH_METERS - point.x_meters,
    })
}
