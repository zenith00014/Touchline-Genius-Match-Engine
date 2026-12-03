//! Deterministic ball-carrying and dribbling resolution.
//!
//! Distances are metres, duration is seconds, and pressure/probability inputs
//! are normalised to the inclusive range 0.0..=1.0. This module is a pure
//! calculation: it does not mutate players, possession, sessions, or events.

use crate::domain::event::Coordinates;
use crate::domain::model::Player;
use crate::domain::pitch::{PITCH_LENGTH_METERS, PITCH_WIDTH_METERS};
const MAX_DURATION_SECONDS: f32 = 30.0;
/// Static-proximity cutoff: the resolver has no defender velocity or reach input.
/// Distance is measured from the carrier's position at action start.
const MAX_CHALLENGE_DISTANCE_METERS: f32 = 3.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CarryStyle {
    /// Controlled movement with the ball.
    Normal,
    /// Faster movement with a larger loss of close control.
    Sprint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CarryOutcome {
    /// The carrier retains the ball without an engaged defender to beat.
    Retained,
    /// The carrier beats the active defender and retains the ball.
    DribbledPast,
    /// The defender wins possession of the ball.
    Dispossessed,
    /// Neither player controls the ball after the challenge.
    LooseBall,
}

/// Defender context for one attempted dribble.
#[derive(Clone, Copy, Debug)]
pub struct DefenderInput<'a> {
    pub player: &'a Player,
    pub position: Coordinates,
    /// Defensive pressure applied to the carrier, from 0.0 (none) to 1.0 (maximum).
    pub pressure: f32,
}

/// Complete, immutable input for a carry calculation.
#[derive(Clone, Copy, Debug)]
pub struct CarryInput<'a> {
    pub carrier: &'a Player,
    pub start_position: Coordinates,
    pub target_position: Coordinates,
    /// Simulated action duration in seconds; must be finite and in (0, 30].
    pub duration_seconds: f32,
    pub style: CarryStyle,
    pub defender: Option<DefenderInput<'a>>,
    /// Explicit deterministic draw used to resolve dribble success, in [0.0, 1.0).
    pub control_roll: f32,
    /// Explicit deterministic draw used to distinguish dispossession from a loose ball,
    /// in [0.0, 1.0). It is only used when a defender is present and the dribble fails.
    pub contest_roll: f32,
}

/// Result of resolving a carry. Positions are pitch coordinates in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarryResult {
    pub outcome: CarryOutcome,
    pub player_position: Coordinates,
    pub ball_position: Coordinates,
    /// Probability of retaining possession against an engaged defender, in [0, 1].
    /// No defender, or one outside challenge range, yields 1.0.
    pub success_probability: f32,
    /// Distance travelled by the carrier during this action, in metres.
    pub distance_moved_meters: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(clippy::enum_variant_names)] // The common Invalid prefix makes validation failures explicit at call sites.
pub enum CarryError {
    InvalidCarrier,
    InvalidDefender,
    InvalidPosition,
    InvalidDuration,
    InvalidPressure,
    InvalidProbabilityInput,
}

impl CarryInput<'_> {
    /// Validate players, pitch coordinates, duration, pressure, and explicit rolls.
    pub fn validate(&self) -> Result<(), CarryError> {
        self.carrier
            .validate()
            .map_err(|_| CarryError::InvalidCarrier)?;
        if !valid_position(self.start_position) || !valid_position(self.target_position) {
            return Err(CarryError::InvalidPosition);
        }
        if !self.duration_seconds.is_finite()
            || self.duration_seconds <= 0.0
            || self.duration_seconds > MAX_DURATION_SECONDS
        {
            return Err(CarryError::InvalidDuration);
        }
        if !valid_roll(self.control_roll) || !valid_roll(self.contest_roll) {
            return Err(CarryError::InvalidProbabilityInput);
        }
        if let Some(defender) = self.defender {
            defender
                .player
                .validate()
                .map_err(|_| CarryError::InvalidDefender)?;
            if !valid_position(defender.position) {
                return Err(CarryError::InvalidPosition);
            }
            if !defender.pressure.is_finite() || !(0.0..=1.0).contains(&defender.pressure) {
                return Err(CarryError::InvalidPressure);
            }
        }
        Ok(())
    }
}

/// Resolve a carry without mutating any input state.
///
/// The carrier's pace and acceleration determine the movement speed; condition
/// scales that speed. Sprinting increases speed but reduces close control.
/// A defender's tackling, strength, and supplied pressure reduce the success
/// probability. Only a defender within 3m of the carrier's starting position
/// participates in the challenge; farther defenders are treated as absent.
/// The 3m cutoff is a bounded static-proximity heuristic: this API has no defender
/// velocity, reach, or trajectory data from which to model a moving challenge.
/// The dribble probability is an uncalibrated weighted linear heuristic clamped
/// to [0.05, 0.95]. Movement is capped by (3 + 0.25 * pace + 0.08 * acceleration)
/// metres/second, multiplied by condition (0.5 + condition/200), sprint (1.25
/// or 1.0), and duration. Dispossession and loose-ball outcomes scale carrier
/// movement to 0.35 and 0.55 respectively; retained/dribbled movement uses 1.0.
/// The two explicit rolls make every outcome reproducible. All output positions
/// remain within the pitch because validated endpoints are interpolated and
/// any loose-ball point is the midpoint of two validated pitch positions.
pub fn resolve_carry(input: CarryInput<'_>) -> Result<CarryResult, CarryError> {
    input.validate()?;

    // A supplied defender is considered engaged only within three metres of
    // the carrier at the start of the action. More distant defenders cannot
    // win the ball in this isolated action resolver.
    let engaged_defender = input.defender.filter(|opponent| {
        distance(input.start_position, opponent.position) <= MAX_CHALLENGE_DISTANCE_METERS
    });
    let probability = engaged_defender.map_or(1.0, |opponent| {
        dribble_success_probability(input.carrier, opponent, input.style)
    });
    let outcome = match engaged_defender {
        None => CarryOutcome::Retained,
        Some(_) if input.control_roll < probability => CarryOutcome::DribbledPast,
        Some(_) if input.contest_roll < 0.75 => CarryOutcome::Dispossessed,
        Some(_) => CarryOutcome::LooseBall,
    };

    let movement_fraction = match outcome {
        CarryOutcome::Retained | CarryOutcome::DribbledPast => 1.0,
        CarryOutcome::Dispossessed => 0.35,
        CarryOutcome::LooseBall => 0.55,
    };
    let requested_distance = distance(input.start_position, input.target_position);
    let pace = f32::from(input.carrier.attributes.pace);
    let acceleration = f32::from(input.carrier.attributes.acceleration);
    let condition_factor = 0.5 + f32::from(input.carrier.condition) / 200.0;
    let style_factor = if input.style == CarryStyle::Sprint {
        1.25
    } else {
        1.0
    };
    let max_distance = (3.0 + pace * 0.25 + acceleration * 0.08)
        * condition_factor
        * style_factor
        * input.duration_seconds;
    let distance_moved = requested_distance.min(max_distance) * movement_fraction;
    let player_position =
        point_towards(input.start_position, input.target_position, distance_moved);

    let ball_position = match outcome {
        CarryOutcome::Retained | CarryOutcome::DribbledPast => player_position,
        CarryOutcome::Dispossessed => engaged_defender
            .map(|opponent| opponent.position)
            .unwrap_or(player_position),
        CarryOutcome::LooseBall => engaged_defender
            .map(|opponent| midpoint(player_position, opponent.position))
            .unwrap_or(player_position),
    };

    Ok(CarryResult {
        outcome,
        player_position,
        ball_position,
        success_probability: probability,
        distance_moved_meters: distance_moved,
    })
}

fn dribble_success_probability(
    carrier: &Player,
    defender: DefenderInput<'_>,
    style: CarryStyle,
) -> f32 {
    let a = &carrier.attributes;
    let d = &defender.player.attributes;
    let sprint_penalty = if style == CarryStyle::Sprint {
        0.08
    } else {
        0.0
    };
    let condition_adjustment = (f32::from(carrier.condition) - 75.0) * 0.0015;
    (0.42
        + f32::from(a.dribbling) * 0.012
        + f32::from(a.technique) * 0.006
        + f32::from(a.decisions) * 0.004
        + f32::from(a.pace) * 0.003
        + f32::from(a.acceleration) * 0.002
        - f32::from(d.tackling) * 0.012
        - f32::from(d.strength) * 0.004
        - defender.pressure * 0.22
        + condition_adjustment
        - sprint_penalty)
        .clamp(0.05, 0.95)
}

fn valid_roll(value: f32) -> bool {
    value.is_finite() && (0.0..1.0).contains(&value)
}

fn valid_position(position: Coordinates) -> bool {
    position.x_meters.is_finite()
        && position.y_meters.is_finite()
        && (0.0..=PITCH_LENGTH_METERS).contains(&position.x_meters)
        && (0.0..=PITCH_WIDTH_METERS).contains(&position.y_meters)
}

fn distance(from: Coordinates, to: Coordinates) -> f32 {
    (to.x_meters - from.x_meters).hypot(to.y_meters - from.y_meters)
}

fn point_towards(from: Coordinates, to: Coordinates, distance_meters: f32) -> Coordinates {
    let total = distance(from, to);
    if total == 0.0 || distance_meters == 0.0 {
        return from;
    }
    let fraction = (distance_meters / total).min(1.0);
    Coordinates {
        x_meters: from.x_meters + (to.x_meters - from.x_meters) * fraction,
        y_meters: from.y_meters + (to.y_meters - from.y_meters) * fraction,
    }
}

fn midpoint(left: Coordinates, right: Coordinates) -> Coordinates {
    Coordinates {
        x_meters: (left.x_meters + right.x_meters) / 2.0,
        y_meters: (left.y_meters + right.y_meters) / 2.0,
    }
}
