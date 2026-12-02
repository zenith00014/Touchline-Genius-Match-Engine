//! Deterministic goalkeeper shot-reaction and save resolution.
//! Distances are metres, speed is metres per second, reaction time is seconds,
//! and probability values are basis points (0..=10_000). The caller supplies
//! the resolution roll; this module never creates randomness.
use crate::domain::event::Coordinates;
use crate::domain::model::{Player, PlayerPosition};

const MAX_PROBABILITY: u16 = 10_000;
const MIN_SHOT_SPEED_MPS: f32 = 0.1;
const MAX_SHOT_SPEED_MPS: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotTrajectory {
    pub origin: Coordinates,
    pub target: Coordinates,
    pub speed_mps: f32,
    pub height_m: f32,
}

impl ShotTrajectory {
    pub fn validate(&self) -> Result<(), String> {
        if !self.origin.is_on_pitch() || !self.target.is_on_pitch() {
            return Err("shot coordinates must be finite and inside the pitch".to_owned());
        }
        if distance(self.origin, self.target) <= f32::EPSILON {
            return Err("shot origin and target must be distinct".to_owned());
        }
        if !self.speed_mps.is_finite()
            || !(MIN_SHOT_SPEED_MPS..=MAX_SHOT_SPEED_MPS).contains(&self.speed_mps)
        {
            return Err("shot speed must be finite and between 0.1 and 60 m/s".to_owned());
        }
        if !self.height_m.is_finite() || !(0.0..=10.0).contains(&self.height_m) {
            return Err("shot height must be finite and between 0 and 10 m".to_owned());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoalkeeperOutcome {
    Catch,
    Parry,
    FailedSave,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReboundDirection {
    /// Normalized direction in the pitch x/y coordinate plane.
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalkeeperActionResult {
    pub outcome: GoalkeeperOutcome,
    pub reaction_time_s: f32,
    pub reach_m: f32,
    pub save_probability_bps: u16,
    pub rebound_direction: Option<ReboundDirection>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalkeeperContext {
    pub position: Coordinates,
    pub goal_centre: Coordinates,
}

impl GoalkeeperContext {
    pub fn validate(&self) -> Result<(), String> {
        if !self.position.is_on_pitch() || !self.goal_centre.is_on_pitch() {
            return Err("goalkeeper and goal coordinates must be inside the pitch".to_owned());
        }
        Ok(())
    }
}

/// Estimate alignment with the shot-to-goal line, returning a quality from 0 to 1.
pub fn positioning_quality(
    goalkeeper: Coordinates,
    shot_origin: Coordinates,
    goal_centre: Coordinates,
) -> f32 {
    let dx = goal_centre.x_meters - shot_origin.x_meters;
    let dy = goal_centre.y_meters - shot_origin.y_meters;
    let length_sq = dx * dx + dy * dy;
    if length_sq <= f32::EPSILON {
        return 0.0;
    }
    let projection = ((goalkeeper.x_meters - shot_origin.x_meters) * dx
        + (goalkeeper.y_meters - shot_origin.y_meters) * dy)
        / length_sq;
    let t = projection.clamp(0.0, 1.0);
    let nearest = Coordinates {
        x_meters: shot_origin.x_meters + t * dx,
        y_meters: shot_origin.y_meters + t * dy,
    };
    (1.0 - distance(goalkeeper, nearest) / 8.0).clamp(0.0, 1.0)
}

/// Resolve a shot with goalkeeper attributes and an explicit roll in 0..=9,999.
/// Identical inputs always produce identical results; heuristics are not calibrated
/// against real-match data.
pub fn resolve_save(
    goalkeeper: &Player,
    context: GoalkeeperContext,
    shot: ShotTrajectory,
    resolution_roll: u16,
) -> Result<GoalkeeperActionResult, String> {
    goalkeeper.validate()?;
    if goalkeeper.position != PlayerPosition::Goalkeeper {
        return Err("player must have the goalkeeper position".to_owned());
    }
    context.validate()?;
    shot.validate()?;
    if resolution_roll >= MAX_PROBABILITY {
        return Err("resolution roll must be between 0 and 9999".to_owned());
    }

    let a = &goalkeeper.attributes;
    let target_distance = distance(context.position, shot.target);
    let reaction_time_s = (0.18 + target_distance / (2.0 + f32::from(a.reflexes) * 0.16)
        - f32::from(a.positioning) * 0.003
        - f32::from(a.decisions) * 0.002)
        .clamp(0.08, 1.5);
    let flight_time = distance(shot.origin, shot.target) / shot.speed_mps;
    let reach_m = (reaction_time_s.min(flight_time)
        * (2.5 + f32::from(a.reflexes) * 0.12)
        + f32::from(a.jumping) * 0.025)
        .clamp(0.0, 5.0);

    let alignment = positioning_quality(context.position, shot.origin, context.goal_centre);
    let height_penalty = (shot.height_m - 1.2).abs() * 0.045;
    let speed_penalty = (shot.speed_mps - 18.0).max(0.0) * 0.006;
    let reach_factor = (reach_m / (target_distance + 0.75)).clamp(0.0, 1.0);
    let skill = (f32::from(a.goalkeeping) * 0.45
        + f32::from(a.reflexes) * 0.30
        + f32::from(a.positioning) * 0.15
        + f32::from(a.decisions) * 0.10)
        / 20.0;
    let probability = (0.08 + skill * 0.34 + alignment * 0.20 + reach_factor * 0.38
        - height_penalty
        - speed_penalty)
        .clamp(0.02, 0.97);
    let save_probability_bps = (probability * f32::from(MAX_PROBABILITY)).round() as u16;

    if resolution_roll >= save_probability_bps {
        return Ok(GoalkeeperActionResult {
            outcome: GoalkeeperOutcome::FailedSave,
            reaction_time_s,
            reach_m,
            save_probability_bps,
            rebound_direction: None,
        });
    }

    let catch_probability = (0.18 + f32::from(a.handling) * 0.035
        - shot.speed_mps * 0.006
        - (shot.height_m - 1.0).abs() * 0.035)
        .clamp(0.05, 0.85);
    let catch_threshold = (catch_probability * f32::from(MAX_PROBABILITY)).round() as u16;
    let outcome = if resolution_roll < catch_threshold.min(save_probability_bps) {
        GoalkeeperOutcome::Catch
    } else {
        GoalkeeperOutcome::Parry
    };
    let rebound_direction = if outcome == GoalkeeperOutcome::Parry {
        Some(parry_rebound_direction(shot, context.position))
    } else {
        None
    };

    Ok(GoalkeeperActionResult {
        outcome,
        reaction_time_s,
        reach_m,
        save_probability_bps,
        rebound_direction,
    })
}

/// Return a unit lateral deflection in pitch x/y coordinates. The incoming
/// direction is target minus origin; the rebound is perpendicular to it, so
/// it cannot continue along the shot toward goal. The keeper's signed offset
/// from the shot line selects the side. An exactly centred keeper uses the
/// positive perpendicular as a stable deterministic tie-break.
fn parry_rebound_direction(
    shot: ShotTrajectory,
    goalkeeper_position: Coordinates,
) -> ReboundDirection {
    let incoming_x = shot.target.x_meters - shot.origin.x_meters;
    let incoming_y = shot.target.y_meters - shot.origin.y_meters;
    let incoming_length = (incoming_x * incoming_x + incoming_y * incoming_y).sqrt();
    let unit_x = incoming_x / incoming_length;
    let unit_y = incoming_y / incoming_length;
    let offset_x = goalkeeper_position.x_meters - shot.origin.x_meters;
    let offset_y = goalkeeper_position.y_meters - shot.origin.y_meters;
    let side = if incoming_x * offset_y - incoming_y * offset_x < 0.0 {
        -1.0
    } else {
        1.0
    };
    ReboundDirection {
        x: -unit_y * side,
        y: unit_x * side,
    }
}

fn distance(a: Coordinates, b: Coordinates) -> f32 {
    let dx = a.x_meters - b.x_meters;
    let dy = a.y_meters - b.y_meters;
    (dx * dx + dy * dy).sqrt()
}
