#[path = "../src/simulation/positioning.rs"]
mod positioning;

mod domain {
    pub use touchline_match_engine::domain::{event, model};
}

use std::collections::HashSet;

use domain::model::{
    Formation, Mentality, Player, PlayerAttributes, PlayerId, PlayerPosition, Tactics, Team, TeamId,
};
use positioning::{
    generate_target_positions, AttackingDirection, PitchArea, PositioningLine, TacticalPhase,
    TargetPosition, PITCH_LENGTH_METERS, PITCH_WIDTH_METERS,
};

fn make_team(formation: Formation) -> Team {
    let positions = [
        PlayerPosition::Goalkeeper,
        PlayerPosition::FullBack,
        PlayerPosition::CentreBack,
        PlayerPosition::CentreBack,
        PlayerPosition::FullBack,
        PlayerPosition::DefensiveMidfielder,
        PlayerPosition::CentralMidfielder,
        PlayerPosition::AttackingMidfielder,
        PlayerPosition::Winger,
        PlayerPosition::Striker,
        PlayerPosition::Striker,
    ];

    let squad: Vec<Player> = positions
        .iter()
        .enumerate()
        .map(|(index, position)| {
            let number = index as u8 + 1;
            Player {
                id: PlayerId(u16::from(number)),
                name: format!("Player {number}"),
                shirt_number: number,
                position: *position,
                attributes: PlayerAttributes::default(),
                condition: 100,
            }
        })
        .collect();

    let starting_xi = squad.iter().map(|player| player.id).collect();
    let mut tactics = Tactics::default();
    tactics.formation = formation;

    Team {
        id: TeamId(1),
        name: "Positioning Test FC".to_owned(),
        squad,
        starting_xi,
        tactics,
    }
}

fn default_team() -> Team {
    make_team(Formation {
        defenders: 4,
        midfielders: 3,
        forwards: 3,
    })
}

fn target_for(targets: &[TargetPosition], player_id: PlayerId) -> TargetPosition {
    *targets
        .iter()
        .find(|target| target.player_id == player_id)
        .expect("every starting player should receive a target")
}

fn lateral_spread(targets: &[TargetPosition]) -> f32 {
    let minimum = targets
        .iter()
        .map(|target| target.position.y_meters)
        .fold(f32::INFINITY, f32::min);
    let maximum = targets
        .iter()
        .map(|target| target.position.y_meters)
        .fold(f32::NEG_INFINITY, f32::max);
    maximum - minimum
}

#[test]
fn generates_valid_target_positions_for_all_eleven_starters() {
    let team = default_team();
    let targets = generate_target_positions(
        &team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .unwrap();

    assert_eq!(targets.len(), 11);

    let player_ids: HashSet<PlayerId> = targets.iter().map(|target| target.player_id).collect();
    assert_eq!(player_ids.len(), 11);
    assert_eq!(player_ids.len(), team.starting_xi.len());

    for target in &targets {
        assert!((0.0..=PITCH_LENGTH_METERS).contains(&target.position.x_meters));
        assert!((0.0..=PITCH_WIDTH_METERS).contains(&target.position.y_meters));
    }

    assert_eq!(
        targets
            .iter()
            .filter(|target| target.line == PositioningLine::Goalkeeper)
            .count(),
        1
    );
    assert_eq!(
        targets
            .iter()
            .filter(|target| target.line == PositioningLine::Defence)
            .count(),
        4
    );
    assert_eq!(
        targets
            .iter()
            .filter(|target| target.line == PositioningLine::Midfield)
            .count(),
        3
    );
    assert_eq!(
        targets
            .iter()
            .filter(|target| target.line == PositioningLine::Attack)
            .count(),
        3
    );

    assert!(targets.iter().any(|target| target.area == PitchArea::Left));
    assert!(targets.iter().any(|target| target.area == PitchArea::Central));
    assert!(targets.iter().any(|target| target.area == PitchArea::Right));
}

#[test]
fn attacking_phase_positions_outfield_players_ahead_of_defensive_phase() {
    let team = default_team();
    let attacking = generate_target_positions(
        &team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .unwrap();
    let defensive = generate_target_positions(
        &team,
        TacticalPhase::Defensive,
        AttackingDirection::LeftToRight,
    )
    .unwrap();

    for target in attacking
        .iter()
        .filter(|target| target.line != PositioningLine::Goalkeeper)
    {
        let defensive_target = target_for(&defensive, target.player_id);
        assert!(target.position.x_meters > defensive_target.position.x_meters);
    }
}

#[test]
fn attacking_direction_mirrors_positions_across_pitch_length() {
    let team = default_team();
    let left_to_right = generate_target_positions(
        &team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .unwrap();
    let right_to_left = generate_target_positions(
        &team,
        TacticalPhase::Attacking,
        AttackingDirection::RightToLeft,
    )
    .unwrap();

    for target in &left_to_right {
        let mirrored = target_for(&right_to_left, target.player_id);
        assert!((target.position.x_meters + mirrored.position.x_meters
            - PITCH_LENGTH_METERS)
            .abs()
            < 0.001);
        assert_eq!(target.position.y_meters, mirrored.position.y_meters);
        assert_eq!(target.area, mirrored.area);
        assert_eq!(target.line, mirrored.line);
    }
}

#[test]
fn width_setting_controls_lateral_spread() {
    let mut narrow_team = default_team();
    narrow_team.tactics.width = 1;
    let mut wide_team = default_team();
    wide_team.tactics.width = 20;

    let narrow = generate_target_positions(
        &narrow_team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .unwrap();
    let wide = generate_target_positions(
        &wide_team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .unwrap();

    assert!(lateral_spread(&wide) > lateral_spread(&narrow));
}

#[test]
fn mentality_and_defensive_line_move_the_shape_forward() {
    let mut cautious_team = default_team();
    cautious_team.tactics.mentality = Mentality::VeryCautious;
    cautious_team.tactics.defensive_line = 1;

    let mut aggressive_team = default_team();
    aggressive_team.tactics.mentality = Mentality::VeryAttacking;
    aggressive_team.tactics.defensive_line = 20;

    let cautious = generate_target_positions(
        &cautious_team,
        TacticalPhase::Defensive,
        AttackingDirection::LeftToRight,
    )
    .unwrap();
    let aggressive = generate_target_positions(
        &aggressive_team,
        TacticalPhase::Defensive,
        AttackingDirection::LeftToRight,
    )
    .unwrap();

    for target in aggressive
        .iter()
        .filter(|target| target.line != PositioningLine::Goalkeeper)
    {
        let cautious_target = target_for(&cautious, target.player_id);
        assert!(target.position.x_meters > cautious_target.position.x_meters);
    }
}

#[test]
fn supports_different_formation_line_counts() {
    for formation in [
        Formation {
            defenders: 4,
            midfielders: 4,
            forwards: 2,
        },
        Formation {
            defenders: 3,
            midfielders: 5,
            forwards: 2,
        },
    ] {
        let team = make_team(formation);
        let targets = generate_target_positions(
            &team,
            TacticalPhase::Defensive,
            AttackingDirection::RightToLeft,
        )
        .unwrap();

        assert_eq!(
            targets
                .iter()
                .filter(|target| target.line == PositioningLine::Defence)
                .count(),
            formation.defenders as usize
        );
        assert_eq!(
            targets
                .iter()
                .filter(|target| target.line == PositioningLine::Midfield)
                .count(),
            formation.midfielders as usize
        );
        assert_eq!(
            targets
                .iter()
                .filter(|target| target.line == PositioningLine::Attack)
                .count(),
            formation.forwards as usize
        );
        assert_eq!(targets.len(), 11);
    }
}

#[test]
fn invalid_tactical_settings_are_rejected() {
    let mut team = default_team();
    team.tactics.width = 21;

    assert!(generate_target_positions(
        &team,
        TacticalPhase::Attacking,
        AttackingDirection::LeftToRight,
    )
    .is_err());
}


fn players_in_lateral_order(
    targets: &[TargetPosition],
    line: PositioningLine,
) -> Vec<PlayerId> {
    let mut players: Vec<_> = targets
        .iter()
        .filter(|target| target.line == line)
        .collect();
    players.sort_by(|left, right| {
        left.position
            .y_meters
            .total_cmp(&right.position.y_meters)
    });
    players.iter().map(|target| target.player_id).collect()
}

#[test]
fn exhaustively_positions_every_valid_formation_and_tactical_extreme() {
    let mentalities = [
        Mentality::VeryCautious,
        Mentality::Cautious,
        Mentality::Balanced,
        Mentality::Attacking,
        Mentality::VeryAttacking,
    ];

    // Formation::validate accepts every positive integer composition of ten.
    for defenders in 1..=8 {
        for midfielders in 1..=(9 - defenders) {
            let forwards = 10 - defenders - midfielders;
            if forwards == 0 {
                continue;
            }
            let formation = Formation {
                defenders,
                midfielders,
                forwards,
            };
            let mut team = make_team(formation);

            team.tactics.width = 1;
            team.tactics.defensive_line = 1;
            team.tactics.mentality = Mentality::Balanced;
            let baseline = generate_target_positions(
                &team,
                TacticalPhase::Attacking,
                AttackingDirection::LeftToRight,
            )
            .unwrap();

            for mentality in mentalities {
                for width in [1, 20] {
                    for defensive_line in [1, 20] {
                        team.tactics.mentality = mentality;
                        team.tactics.width = width;
                        team.tactics.defensive_line = defensive_line;

                        for phase in [TacticalPhase::Attacking, TacticalPhase::Defensive] {
                            let left_to_right = generate_target_positions(
                                &team,
                                phase,
                                AttackingDirection::LeftToRight,
                            )
                            .unwrap();
                            let repeated = generate_target_positions(
                                &team,
                                phase,
                                AttackingDirection::LeftToRight,
                            )
                            .unwrap();
                            let right_to_left = generate_target_positions(
                                &team,
                                phase,
                                AttackingDirection::RightToLeft,
                            )
                            .unwrap();

                            assert_eq!(left_to_right, repeated, "output must be deterministic");
                            assert_eq!(left_to_right.len(), 11);
                            assert_eq!(
                                left_to_right
                                    .iter()
                                    .map(|target| target.player_id)
                                    .collect::<HashSet<_>>()
                                    .len(),
                                11,
                                "every starter must occur exactly once"
                            );
                            assert_eq!(
                                left_to_right
                                    .iter()
                                    .filter(|target| target.line == PositioningLine::Goalkeeper)
                                    .count(),
                                1
                            );
                            for (line, expected) in [
                                (PositioningLine::Defence, defenders),
                                (PositioningLine::Midfield, midfielders),
                                (PositioningLine::Attack, forwards),
                            ] {
                                assert_eq!(
                                    left_to_right
                                        .iter()
                                        .filter(|target| target.line == line)
                                        .count(),
                                    usize::from(expected)
                                );
                                assert_eq!(
                                    players_in_lateral_order(&left_to_right, line),
                                    players_in_lateral_order(&baseline, line),
                                    "player-to-lane assignment must not depend on tactics or phase"
                                );
                            }

                            for target in &left_to_right {
                                assert!(target.position.x_meters.is_finite());
                                assert!(target.position.y_meters.is_finite());
                                assert!(
                                    (0.0..=PITCH_LENGTH_METERS)
                                        .contains(&target.position.x_meters)
                                );
                                assert!(
                                    (0.0..=PITCH_WIDTH_METERS)
                                        .contains(&target.position.y_meters)
                                );

                                let mirrored = target_for(&right_to_left, target.player_id);
                                assert!(
                                    (target.position.x_meters + mirrored.position.x_meters
                                        - PITCH_LENGTH_METERS)
                                        .abs()
                                        < 0.001
                                );
                                assert_eq!(target.position.y_meters, mirrored.position.y_meters);
                                assert_eq!(target.line, mirrored.line);
                                assert_eq!(target.area, mirrored.area);
                            }
                        }
                    }
                }
            }
        }
    }
}
