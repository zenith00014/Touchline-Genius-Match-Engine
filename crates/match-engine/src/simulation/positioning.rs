use std::error::Error;
use std::fmt;

use crate::domain::event::Coordinates;
use crate::domain::model::{Player, PlayerId, PlayerPosition, Team};

/// Regulation pitch length in metres.
pub const PITCH_LENGTH_METERS: f32 = 105.0;
/// Regulation pitch width in metres.
pub const PITCH_WIDTH_METERS: f32 = 68.0;

/// The team's phase of play when target positions are calculated.
///
/// Attacking positions use a higher longitudinal progress than defensive
/// positions; the same formation, mentality, and tactical settings are used
/// for both phases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TacticalPhase {
    Attacking,
    Defensive,
}

/// The direction in which the team is attacking.
///
/// `LeftToRight` maps attacking progress to increasing x; `RightToLeft`
/// mirrors x across the 105 m pitch length. Lateral y coordinates are unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackingDirection {
    /// The team attacks from x = 0 m toward x = 105 m.
    LeftToRight,
    /// The team attacks from x = 105 m toward x = 0 m.
    RightToLeft,
}

/// Broad lateral area occupied by a target position.
///
/// Areas use the fixed pitch y-axis, not the team's attacking direction:
/// low y is `Left`, high y is `Right`, and the middle third is `Central`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PitchArea {
    Left,
    Central,
    Right,
}

/// The formation line assigned to a starting player.
///
/// Outfield line counts come directly from the validated formation. Players
/// are assigned by positional suitability, then ascending player ID as a
/// deterministic tie-breaker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PositioningLine {
    Goalkeeper,
    Defence,
    Midfield,
    Attack,
}

/// A player's target location for the current tactical phase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TargetPosition {
    pub player_id: PlayerId,
    pub line: PositioningLine,
    pub area: PitchArea,
    /// Target coordinates in metres, measured from the pitch origin.
    pub position: Coordinates,
}

/// An error returned when a team cannot be used for positioning.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PositioningError {
    InvalidTeam(String),
}

impl fmt::Display for PositioningError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTeam(message) => {
                write!(formatter, "invalid team for positioning: {message}")
            }
        }
    }
}

impl Error for PositioningError {}

/// Generate one on-pitch target position for each of the eleven starters.
///
/// Coordinates and pitch dimensions are expressed in metres. The x-axis runs
/// along the 105 m pitch length and the y-axis runs along its 68 m width.
/// Higher width settings spread each multi-player formation line farther
/// across the pitch; higher defensive-line settings move the outfield shape
/// toward the opponent's goal. Width and defensive-line settings are validated
/// in the inclusive range 1..=20. Mentality has five ordered values from
/// `VeryCautious` through `VeryAttacking`. Attacking and defensive phases shift
/// the outfield shape forward and backward respectively.
///
/// The goalkeeper is always placed on the centre of the pitch width; its
/// longitudinal target depends on phase, mentality, and defensive-line setting,
/// but not formation or width. For each outfield line, suitable players are
/// ordered by position priority and player ID, then assigned to lanes from the
/// centre outward. The function is deterministic and does not mutate the team
/// or any match state.
pub fn generate_target_positions(
    team: &Team,
    phase: TacticalPhase,
    direction: AttackingDirection,
) -> Result<Vec<TargetPosition>, PositioningError> {
    team.validate()
        .map_err(PositioningError::InvalidTeam)?;

    let starters: Vec<&Player> = team
        .starting_xi
        .iter()
        .filter_map(|player_id| team.squad.iter().find(|player| player.id == *player_id))
        .collect();

    let goalkeeper = starters
        .iter()
        .copied()
        .find(|player| player.position == PlayerPosition::Goalkeeper)
        .ok_or_else(|| {
            PositioningError::InvalidTeam(
                "starting eleven must contain exactly one goalkeeper".to_owned(),
            )
        })?;

    let mut outfield: Vec<&Player> = starters
        .into_iter()
        .filter(|player| player.position != PlayerPosition::Goalkeeper)
        .collect();

    let formation = team.tactics.formation;
    let defenders = take_line(
        &mut outfield,
        formation.defenders as usize,
        PositioningLine::Defence,
    );
    let midfielders = take_line(
        &mut outfield,
        formation.midfielders as usize,
        PositioningLine::Midfield,
    );
    let forwards = take_line(&mut outfield, formation.forwards as usize, PositioningLine::Attack);

    let mentality_shift = mentality_shift(team.tactics.mentality);
    let defensive_line_shift = (f32::from(team.tactics.defensive_line) - 10.0) * 0.55;
    let lateral_half_span = 17.0
        + (f32::from(team.tactics.width) - 1.0) / 19.0
            * (PITCH_WIDTH_METERS / 2.0 - 1.5 - 17.0);

    let goalkeeper_progress = match phase {
        TacticalPhase::Attacking => 7.0,
        TacticalPhase::Defensive => 4.5,
    } + mentality_shift * 0.3
        + defensive_line_shift * 0.1;

    let mut targets = Vec::with_capacity(11);
    targets.push(target(
        goalkeeper.id,
        PositioningLine::Goalkeeper,
        goalkeeper_progress,
        PITCH_WIDTH_METERS / 2.0,
        direction,
    ));

    append_line(
        &mut targets,
        defenders,
        PositioningLine::Defence,
        base_progress(phase, PositioningLine::Defence)
            + mentality_shift
            + defensive_line_shift,
        lateral_half_span,
        direction,
    );
    append_line(
        &mut targets,
        midfielders,
        PositioningLine::Midfield,
        base_progress(phase, PositioningLine::Midfield)
            + mentality_shift
            + defensive_line_shift * 0.35,
        lateral_half_span,
        direction,
    );
    append_line(
        &mut targets,
        forwards,
        PositioningLine::Attack,
        base_progress(phase, PositioningLine::Attack)
            + mentality_shift
            + defensive_line_shift * 0.15,
        lateral_half_span,
        direction,
    );

    Ok(targets)
}

fn take_line<'a>(
    remaining: &mut Vec<&'a Player>,
    count: usize,
    line: PositioningLine,
) -> Vec<&'a Player> {
    remaining.sort_by_key(|player| {
        (
            centrality_priority(player.position, line),
            player.id.0,
        )
    });
    remaining.drain(..count).collect()
}

// Lower values indicate a better positional fit for the requested formation line.
fn centrality_priority(position: PlayerPosition, line: PositioningLine) -> u8 {
    match line {
        PositioningLine::Goalkeeper => 0,
        PositioningLine::Defence => match position {
            PlayerPosition::CentreBack => 0,
            PlayerPosition::FullBack => 1,
            _ => 2,
        },
        PositioningLine::Midfield => match position {
            PlayerPosition::CentralMidfielder | PlayerPosition::DefensiveMidfielder => 0,
            PlayerPosition::AttackingMidfielder => 1,
            PlayerPosition::Winger => 2,
            _ => 3,
        },
        PositioningLine::Attack => match position {
            PlayerPosition::Striker => 0,
            PlayerPosition::Winger => 1,
            PlayerPosition::AttackingMidfielder => 2,
            _ => 3,
        },
    }
}

fn mentality_shift(mentality: crate::domain::model::Mentality) -> f32 {
    use crate::domain::model::Mentality;

    match mentality {
        Mentality::VeryCautious => -5.0,
        Mentality::Cautious => -2.5,
        Mentality::Balanced => 0.0,
        Mentality::Attacking => 2.5,
        Mentality::VeryAttacking => 5.0,
    }
}

fn base_progress(phase: TacticalPhase, line: PositioningLine) -> f32 {
    match (phase, line) {
        (TacticalPhase::Attacking, PositioningLine::Defence) => 34.0,
        (TacticalPhase::Attacking, PositioningLine::Midfield) => 54.0,
        (TacticalPhase::Attacking, PositioningLine::Attack) => 75.0,
        (TacticalPhase::Defensive, PositioningLine::Defence) => 22.0,
        (TacticalPhase::Defensive, PositioningLine::Midfield) => 40.0,
        (TacticalPhase::Defensive, PositioningLine::Attack) => 57.0,
        (_, PositioningLine::Goalkeeper) => 5.0,
    }
}

// Assign the most position-suitable players to the centre lanes first. Equal
// suitability is resolved by PlayerId before the symmetric centre-out lane order.
fn append_line(
    targets: &mut Vec<TargetPosition>,
    mut players: Vec<&Player>,
    line: PositioningLine,
    progress: f32,
    lateral_half_span: f32,
    direction: AttackingDirection,
) {
    let count = players.len();
    let mut lane_order: Vec<usize> = (0..count).collect();
    lane_order.sort_by_key(|index| (2 * *index).abs_diff(count.saturating_sub(1)));
    players.sort_by_key(|player| {
        (
            centrality_priority(player.position, line),
            player.id.0,
        )
    });

    for (player, lane_index) in players.into_iter().zip(lane_order) {
        let y = lane_coordinate(lane_index, count, lateral_half_span);
        targets.push(target(player.id, line, progress, y, direction));
    }
}

fn lane_coordinate(index: usize, count: usize, lateral_half_span: f32) -> f32 {
    if count <= 1 {
        return PITCH_WIDTH_METERS / 2.0;
    }

    let fraction = index as f32 / (count - 1) as f32;
    PITCH_WIDTH_METERS / 2.0 - lateral_half_span + 2.0 * lateral_half_span * fraction
}

fn target(
    player_id: PlayerId,
    line: PositioningLine,
    progress: f32,
    y: f32,
    direction: AttackingDirection,
) -> TargetPosition {
    let progress = progress.clamp(1.0, PITCH_LENGTH_METERS - 1.0);
    let x = match direction {
        AttackingDirection::LeftToRight => progress,
        AttackingDirection::RightToLeft => PITCH_LENGTH_METERS - progress,
    };
    let position = Coordinates {
        x_meters: x,
        y_meters: y.clamp(0.0, PITCH_WIDTH_METERS),
    };

    TargetPosition {
        player_id,
        line,
        area: pitch_area(position.y_meters),
        position,
    }
}

fn pitch_area(y: f32) -> PitchArea {
    let third = PITCH_WIDTH_METERS / 3.0;
    if y < third {
        PitchArea::Left
    } else if y > 2.0 * third {
        PitchArea::Right
    } else {
        PitchArea::Central
    }
}
