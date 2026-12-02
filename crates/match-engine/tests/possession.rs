// Exercise the assigned module directly until the coordinator registers it
// in domain/mod.rs during integration.
mod domain {
    pub mod model {
        pub use touchline_match_engine::domain::model::*;
    }
}

#[path = "../src/domain/possession.rs"]
mod possession;

use possession::{test_support, Possession, PossessionChange, PossessionPhase};
use touchline_match_engine::domain::model::{
    Player, PlayerAttributes, PlayerId, PlayerPosition, Tactics, Team, TeamId,
};

fn team(team_id: u8, player_ids: &[u16]) -> Team {
    let squad = player_ids
        .iter()
        .enumerate()
        .map(|(index, player_id)| Player {
            id: PlayerId(*player_id),
            name: format!("Player {player_id}"),
            shirt_number: u8::try_from(index + 1).unwrap_or(u8::MAX),
            position: if index == 0 {
                PlayerPosition::Goalkeeper
            } else {
                PlayerPosition::CentralMidfielder
            },
            attributes: PlayerAttributes::default(),
            condition: 100,
        })
        .collect();

    Team {
        id: TeamId(team_id),
        name: format!("Team {team_id}"),
        squad,
        starting_xi: Vec::new(),
        tactics: Tactics::default(),
    }
}

#[test]
fn controlled_possession_tracks_team_player_and_duration() {
    let home = team(1, &[10, 11]);
    let away = team(2, &[20]);
    let teams = [home.clone(), away.clone()];
    let mut possession = Possession::new();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .unwrap();
    possession.advance_time(45).unwrap();

    assert_eq!(possession.current_team_id(), Some(home.id));
    assert_eq!(possession.controlling_player_id(), Some(PlayerId(10)));
    assert_eq!(possession.phase(), PossessionPhase::Controlled);
    assert_eq!(possession.duration_seconds(), 45);
    assert_eq!(possession.elapsed_match_seconds(), 45);
    assert!(possession.validate(&teams).is_ok());
}

#[test]
fn changing_controller_within_same_team_preserves_possession_duration() {
    let home = team(1, &[10, 11]);
    let teams = [home.clone()];
    let mut possession = Possession::new();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .unwrap();
    possession.advance_time(25).unwrap();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(11)),
            &teams,
        )
        .unwrap();

    assert_eq!(possession.controlling_player_id(), Some(PlayerId(11)));
    assert_eq!(possession.duration_seconds(), 25);
    assert_eq!(possession.changes().len(), 2);
    assert_eq!(possession.changes()[1].player_before, Some(PlayerId(10)));
    assert_eq!(possession.changes()[1].player_after, Some(PlayerId(11)));
}

#[test]
fn changing_team_resets_duration_and_records_transition() {
    let home = team(1, &[10]);
    let away = team(2, &[20]);
    let teams = [home.clone(), away.clone()];
    let mut possession = Possession::new();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .unwrap();
    possession.advance_time(60).unwrap();
    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(away.id),
            Some(PlayerId(20)),
            &teams,
        )
        .unwrap();

    assert_eq!(possession.current_team_id(), Some(away.id));
    assert_eq!(possession.controlling_player_id(), Some(PlayerId(20)));
    assert_eq!(possession.duration_seconds(), 0);
    assert_eq!(possession.changes().len(), 2);
    assert_eq!(possession.changes()[1].elapsed_match_seconds, 60);
    assert!(possession.validate(&teams).is_ok());
}

#[test]
fn losing_control_resets_duration_and_non_controlled_phases_have_no_owner() {
    let home = team(1, &[10]);
    let teams = [home.clone()];
    let mut possession = Possession::new();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .unwrap();
    possession.advance_time(18).unwrap();

    possession
        .set_state(PossessionPhase::Contested, None, None, &teams)
        .unwrap();
    assert_eq!(possession.duration_seconds(), 0);
    assert_eq!(possession.current_team_id(), None);
    assert_eq!(possession.controlling_player_id(), None);

    possession.advance_time(7).unwrap();
    possession
        .set_state(PossessionPhase::Loose, None, None, &teams)
        .unwrap();
    assert_eq!(possession.phase(), PossessionPhase::Loose);
    assert_eq!(possession.duration_seconds(), 0);
    assert_eq!(possession.elapsed_match_seconds(), 25);

    possession
        .set_state(PossessionPhase::None, None, None, &teams)
        .unwrap();
    assert_eq!(possession.phase(), PossessionPhase::None);
    assert_eq!(possession.changes().len(), 4);
}

#[test]
fn invalid_team_player_combinations_are_rejected_without_mutation() {
    let home = team(1, &[10]);
    let away = team(2, &[20]);
    let teams = [home.clone(), away.clone()];
    let mut possession = Possession::new();

    assert!(possession
        .set_state(PossessionPhase::Controlled, None, Some(PlayerId(10)), &teams)
        .is_err());
    assert!(possession
        .set_state(PossessionPhase::Controlled, Some(home.id), None, &teams)
        .is_err());
    assert!(possession
        .set_state(
            PossessionPhase::Controlled,
            Some(TeamId(99)),
            Some(PlayerId(10)),
            &teams,
        )
        .is_err());
    assert!(possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(20)),
            &teams,
        )
        .is_err());
    assert!(possession
        .set_state(PossessionPhase::Loose, Some(home.id), None, &teams)
        .is_err());

    assert_eq!(possession.phase(), PossessionPhase::None);
    assert_eq!(possession.current_team_id(), None);
    assert_eq!(possession.controlling_player_id(), None);
    assert_eq!(possession.changes().len(), 0);
}

#[test]
fn duplicate_roster_ownership_is_rejected() {
    let home = team(1, &[10]);
    let away = team(2, &[10]);
    let teams = [home.clone(), away];
    let mut possession = Possession::new();

    assert!(possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .is_err());
}

#[test]
fn identical_state_is_not_recorded_as_a_new_change() {
    let home = team(1, &[10]);
    let teams = [home.clone()];
    let mut possession = Possession::new();

    for _ in 0..2 {
        possession
            .set_state(
                PossessionPhase::Controlled,
                Some(home.id),
                Some(PlayerId(10)),
                &teams,
            )
            .unwrap();
    }

    assert_eq!(possession.changes().len(), 1);
}

#[test]
fn elapsed_time_overflow_does_not_partially_update_state() {
    let mut possession = Possession::new();

    possession.advance_time(u64::MAX).unwrap();
    assert!(possession.advance_time(1).is_err());
    assert_eq!(possession.elapsed_match_seconds(), u64::MAX);
    assert_eq!(possession.duration_seconds(), 0);
}


fn change(
    elapsed_match_seconds: u64,
    phase_before: PossessionPhase,
    phase_after: PossessionPhase,
    team_before: Option<TeamId>,
    team_after: Option<TeamId>,
    player_before: Option<PlayerId>,
    player_after: Option<PlayerId>,
) -> PossessionChange {
    PossessionChange {
        elapsed_match_seconds,
        phase_before,
        phase_after,
        team_before,
        team_after,
        player_before,
        player_after,
    }
}

#[test]
fn validates_complete_multi_transition_history_and_duration_continuity() {
    let home = team(1, &[10, 11]);
    let away = team(2, &[20]);
    let teams = [home.clone(), away.clone()];
    let mut possession = Possession::new();

    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
            &teams,
        )
        .unwrap();
    possession.advance_time(12).unwrap();
    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(11)),
            &teams,
        )
        .unwrap();
    possession.advance_time(8).unwrap();
    possession
        .set_state(PossessionPhase::Contested, None, None, &teams)
        .unwrap();
    possession.advance_time(3).unwrap();
    possession
        .set_state(
            PossessionPhase::Controlled,
            Some(away.id),
            Some(PlayerId(20)),
            &teams,
        )
        .unwrap();
    possession.advance_time(5).unwrap();

    assert_eq!(possession.elapsed_match_seconds(), 28);
    assert_eq!(possession.duration_seconds(), 5);
    assert!(possession.validate(&teams).is_ok());
}

#[test]
fn rejects_invalid_controlled_state_in_history() {
    let home = team(1, &[10]);
    let teams = [home.clone()];
    let invalid = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
        ),
        5,
        5,
        vec![change(
            0,
            PossessionPhase::None,
            PossessionPhase::Controlled,
            None,
            Some(home.id),
            None,
            None,
        )],
    );

    assert!(invalid.validate(&teams).is_err());
}

#[test]
fn rejects_invalid_uncontrolled_state_in_history() {
    let home = team(1, &[10]);
    let teams = [home.clone()];
    let invalid = test_support::with_history(
        (PossessionPhase::None, None, None),
        5,
        0,
        vec![change(
            0,
            PossessionPhase::None,
            PossessionPhase::Loose,
            None,
            Some(home.id),
            None,
            None,
        )],
    );

    assert!(invalid.validate(&teams).is_err());
}

#[test]
fn rejects_broken_history_chain_and_history_not_matching_current_state() {
    let home = team(1, &[10, 11]);
    let away = team(2, &[20]);
    let teams = [home.clone(), away.clone()];
    let broken_chain = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(away.id),
            Some(PlayerId(20)),
        ),
        10,
        10,
        vec![
            change(
                0,
                PossessionPhase::None,
                PossessionPhase::Controlled,
                None,
                Some(home.id),
                None,
                Some(PlayerId(10)),
            ),
            change(
                5,
                PossessionPhase::Controlled,
                PossessionPhase::Controlled,
                Some(away.id),
                Some(away.id),
                Some(PlayerId(20)),
                Some(PlayerId(20)),
            ),
        ],
    );

    assert!(broken_chain.validate(&teams).is_err());
}

#[test]
fn rejects_disordered_history_timestamps() {
    let home = team(1, &[10, 11]);
    let teams = [home.clone()];
    let disordered = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(11)),
        ),
        10,
        10,
        vec![
            change(
                5,
                PossessionPhase::None,
                PossessionPhase::Controlled,
                None,
                Some(home.id),
                None,
                Some(PlayerId(10)),
            ),
            change(
                3,
                PossessionPhase::Controlled,
                PossessionPhase::Controlled,
                Some(home.id),
                Some(home.id),
                Some(PlayerId(10)),
                Some(PlayerId(11)),
            ),
        ],
    );

    assert!(disordered.validate(&teams).is_err());
}

#[test]
fn rejects_duration_that_breaks_control_continuity() {
    let home = team(1, &[10, 11]);
    let teams = [home.clone()];
    let inconsistent = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(11)),
        ),
        10,
        4,
        vec![
            change(
                0,
                PossessionPhase::None,
                PossessionPhase::Controlled,
                None,
                Some(home.id),
                None,
                Some(PlayerId(10)),
            ),
            change(
                6,
                PossessionPhase::Controlled,
                PossessionPhase::Controlled,
                Some(home.id),
                Some(home.id),
                Some(PlayerId(10)),
                Some(PlayerId(11)),
            ),
        ],
    );

    assert!(inconsistent.validate(&teams).is_err());
}


#[test]
fn rejects_history_that_does_not_reach_current_state() {
    let home = team(1, &[10, 11]);
    let teams = [home.clone()];
    let mismatch = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(11)),
        ),
        10,
        10,
        vec![change(
            0,
            PossessionPhase::None,
            PossessionPhase::Controlled,
            None,
            Some(home.id),
            None,
            Some(PlayerId(10)),
        )],
    );

    assert!(mismatch.validate(&teams).is_err());
}

#[test]
fn rejects_history_transition_after_elapsed_match_time() {
    let home = team(1, &[10]);
    let teams = [home.clone()];
    let future = test_support::with_history(
        (
            PossessionPhase::Controlled,
            Some(home.id),
            Some(PlayerId(10)),
        ),
        5,
        5,
        vec![change(
            6,
            PossessionPhase::None,
            PossessionPhase::Controlled,
            None,
            Some(home.id),
            None,
            Some(PlayerId(10)),
        )],
    );

    assert!(future.validate(&teams).is_err());
}
