//! Deterministic shot evaluation and resolution.
//!
//! Distances are measured in metres, angles in degrees, and probability values
//! are percentages. This module does not mutate match state, record events, or
//! model goalkeeper reactions. The caller supplies the baseline save chance
//! produced by its goalkeeper/defensive model and all resolution rolls.

use crate::{Coordinates, PlayerAttributes};

/// Regulation goal width, in metres.
pub const GOAL_WIDTH_METERS: f32 = 7.32;
const PITCH_LENGTH_METERS: f32 = 105.0;
const PITCH_WIDTH_METERS: f32 = 68.0;
const GOAL_CENTER_Y_METERS: f32 = PITCH_WIDTH_METERS / 2.0;
const GOAL_HALF_WIDTH_METERS: f32 = GOAL_WIDTH_METERS / 2.0;

/// Which goal the shooter is attacking in the pitch coordinate system.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoalSide {
    /// Goal on the x = 0 m touchline end.
    Left,
    /// Goal on the x = 105 m touchline end.
    Right,
}

/// The technique selected for a shot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShotType {
    /// A balanced attempt with no special accuracy or power modifier.
    Normal,
    /// Prioritises placement and accuracy over power.
    Placed,
    /// Prioritises shot power, reducing accuracy but making saves harder.
    Powerful,
}

/// The resolved result of a shot attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShotOutcome {
    Goal,
    Saved,
    Blocked,
    Missed,
}

/// Explicit rolls used to resolve a shot without an internal random generator.
///
/// Every roll must be an integer in 0..100 (0 through 99). A roll succeeds
/// when it is strictly lower than its corresponding probability percentage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShotRolls {
    /// Resolves whether a defender blocks the attempt.
    pub block: u8,
    /// Resolves whether the shot is on target.
    pub accuracy: u8,
    /// Resolves whether the goalkeeper saves an on-target attempt.
    pub save: u8,
}

/// Inputs required to resolve one shot attempt.
#[derive(Clone, Copy, Debug)]
pub struct ShotRequest<'a> {
    /// Attributes of the player taking the shot.
    pub shooter: &'a PlayerAttributes,
    /// Shot origin in pitch coordinates, in metres.
    pub origin: Coordinates,
    /// The goal being attacked.
    pub goal_side: GoalSide,
    pub shot_type: ShotType,
    /// Defensive pressure from 0 (none) to 100 (maximum).
    pub defensive_pressure: u8,
    /// Baseline probability that the goalkeeper saves an on-target shot.
    /// This is supplied by the caller and must be between 0 and 100.
    pub goalkeeper_save_probability_percent: u8,
    /// Deterministic resolution values, each between 0 and 99.
    pub rolls: ShotRolls,
}

/// Geometric information for a shot from a pitch position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotGeometry {
    /// Straight-line distance from the origin to the centre of the goal, metres.
    pub distance_to_goal_meters: f32,
    /// Visible angle between the two goalposts, in degrees.
    pub angle_degrees: f32,
    /// Centre of the attacked goal line, in pitch coordinates.
    pub goal_center: Coordinates,
}

/// Probabilities and outcome returned for a shot attempt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotResult {
    pub shot_type: ShotType,
    pub geometry: ShotGeometry,
    /// Probability of the shot being on target, from 0 to 100.
    pub accuracy_probability_percent: u8,
    /// Probability that a defender blocks the attempt, from 0 to 100.
    pub block_probability_percent: u8,
    /// Effective save probability after the shot-type modifier, from 0 to 100.
    pub save_probability_percent: u8,
    pub outcome: ShotOutcome,
}

/// Errors produced when a shot request contains invalid values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShotError {
    InvalidShooterAttributes,
    OriginOutsidePitch,
    DefensivePressureOutOfRange,
    SaveProbabilityOutOfRange,
    RollOutOfRange,
}

impl std::fmt::Display for ShotError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidShooterAttributes => "shooter attributes must be between 1 and 20",
            Self::OriginOutsidePitch => "shot origin must be inside the pitch",
            Self::DefensivePressureOutOfRange => {
                "defensive pressure must be between 0 and 100"
            }
            Self::SaveProbabilityOutOfRange => {
                "goalkeeper save probability must be between 0 and 100"
            }
            Self::RollOutOfRange => "shot rolls must be between 0 and 99",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ShotError {}

/// Calculates the straight-line distance to goal and the visible goal angle.
///
/// The goal line is at x = 0 m for `GoalSide::Left` and x = 105 m for
/// `GoalSide::Right`. The angle is the included angle between rays from the
/// shot origin to the two goalposts. All coordinates and returned distances
/// are in metres.
pub fn calculate_shot_geometry(
    origin: Coordinates,
    goal_side: GoalSide,
) -> Result<ShotGeometry, ShotError> {
    if !origin.is_on_pitch() {
        return Err(ShotError::OriginOutsidePitch);
    }

    let goal_x = match goal_side {
        GoalSide::Left => 0.0,
        GoalSide::Right => PITCH_LENGTH_METERS,
    };
    let goal_center = Coordinates {
        x_meters: goal_x,
        y_meters: GOAL_CENTER_Y_METERS,
    };
    let distance_x = goal_center.x_meters - origin.x_meters;
    let distance_y = goal_center.y_meters - origin.y_meters;
    let distance_to_goal_meters = distance_x.hypot(distance_y);

    let left_post_x = goal_x - origin.x_meters;
    let left_post_y = GOAL_CENTER_Y_METERS - GOAL_HALF_WIDTH_METERS - origin.y_meters;
    let right_post_x = goal_x - origin.x_meters;
    let right_post_y = GOAL_CENTER_Y_METERS + GOAL_HALF_WIDTH_METERS - origin.y_meters;

    let cross_product = left_post_x * right_post_y - left_post_y * right_post_x;
    let dot_product = left_post_x * right_post_x + left_post_y * right_post_y;
    let angle_degrees = cross_product
        .atan2(dot_product)
        .abs()
        .to_degrees()
        .clamp(0.0, 180.0);

    Ok(ShotGeometry {
        distance_to_goal_meters,
        angle_degrees,
        goal_center,
    })
}

/// Resolves a shot using only the supplied input values.
///
/// Skill, distance, angle, shot type, and pressure determine the on-target and
/// block probabilities. If the shot is on target and not blocked, the supplied
/// goalkeeper save probability determines whether it is saved or scored. No
/// random values are generated and no match/session state is changed.
pub fn resolve_shot(request: ShotRequest<'_>) -> Result<ShotResult, ShotError> {
    if !request.shooter.is_valid() {
        return Err(ShotError::InvalidShooterAttributes);
    }
    if request.defensive_pressure > 100 {
        return Err(ShotError::DefensivePressureOutOfRange);
    }
    if request.goalkeeper_save_probability_percent > 100 {
        return Err(ShotError::SaveProbabilityOutOfRange);
    }
    if [request.rolls.block, request.rolls.accuracy, request.rolls.save]
        .into_iter()
        .any(|roll| roll >= 100)
    {
        return Err(ShotError::RollOutOfRange);
    }

    let geometry = calculate_shot_geometry(request.origin, request.goal_side)?;
    let accuracy_probability_percent = accuracy_probability(
        request.shooter,
        geometry,
        request.shot_type,
        request.defensive_pressure,
    );
    let block_probability_percent =
        block_probability(request.shot_type, request.defensive_pressure);
    let save_probability_percent = save_probability(
        request.shot_type,
        request.goalkeeper_save_probability_percent,
    );

    let outcome = if request.rolls.block < block_probability_percent {
        ShotOutcome::Blocked
    } else if request.rolls.accuracy >= accuracy_probability_percent {
        ShotOutcome::Missed
    } else if request.rolls.save < save_probability_percent {
        ShotOutcome::Saved
    } else {
        ShotOutcome::Goal
    };

    Ok(ShotResult {
        shot_type: request.shot_type,
        geometry,
        accuracy_probability_percent,
        block_probability_percent,
        save_probability_percent,
        outcome,
    })
}

fn accuracy_probability(
    shooter: &PlayerAttributes,
    geometry: ShotGeometry,
    shot_type: ShotType,
    defensive_pressure: u8,
) -> u8 {
    let close_range_skill = f32::from(shooter.finishing) * 0.50
        + f32::from(shooter.technique) * 0.30
        + f32::from(shooter.composure) * 0.20;
    let long_shot_weight = ((geometry.distance_to_goal_meters - 18.0) / 22.0)
        .clamp(0.0, 0.55);
    let effective_skill = close_range_skill * (1.0 - long_shot_weight)
        + f32::from(shooter.long_shots) * long_shot_weight;

    let skill_accuracy = 30.0 + (effective_skill - 1.0) * (50.0 / 19.0);
    let distance_penalty = (geometry.distance_to_goal_meters - 12.0).max(0.0) * 1.15;
    let angle_penalty = (42.0 - geometry.angle_degrees).max(0.0) * 0.35;
    let pressure_penalty = f32::from(defensive_pressure) * 0.22;
    let shot_type_modifier = match shot_type {
        ShotType::Normal => 0.0,
        ShotType::Placed => 7.0,
        ShotType::Powerful => -7.0,
    };

    (skill_accuracy + shot_type_modifier
        - distance_penalty
        - angle_penalty
        - pressure_penalty)
        .round()
        .clamp(3.0, 97.0) as u8
}

fn block_probability(shot_type: ShotType, defensive_pressure: u8) -> u8 {
    let shot_type_modifier = match shot_type {
        ShotType::Normal => 0.0,
        ShotType::Placed => -2.0,
        ShotType::Powerful => 5.0,
    };
    (3.0 + f32::from(defensive_pressure) * 0.42 + shot_type_modifier)
        .round()
        .clamp(1.0, 60.0) as u8
}

fn save_probability(shot_type: ShotType, baseline_probability: u8) -> u8 {
    let shot_type_modifier: i16 = match shot_type {
        ShotType::Normal => 0,
        ShotType::Placed => 3,
        ShotType::Powerful => -8,
    };
    (i16::from(baseline_probability) + shot_type_modifier).clamp(0, 100) as u8
}
