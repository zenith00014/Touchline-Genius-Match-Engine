use match_core::{EventKind, MatchEvent, TeamSide};

/// Converts recorded events into text. It never simulates or mutates match state.
pub fn render_event(event: &MatchEvent, home_name: &str, away_name: &str) -> String {
    let team = match event.side {
        Some(TeamSide::Home) => home_name,
        Some(TeamSide::Away) => away_name,
        None => "The teams",
    };
    let player = event.primary_player_id.as_deref().unwrap_or("A player");
    let minute = event.clock_seconds / 60;
    let clock = format!("{}'", minute);

    let sentence = match event.kind {
        EventKind::KickOff => format!("{team} get the match underway."),
        EventKind::PassCompleted => format!("{player} completes a pass."),
        EventKind::PassIntercepted | EventKind::Interception => {
            format!("{player} reads the pass and intercepts.")
        }
        EventKind::Dribble => format!("{player} drives forward with the ball."),
        EventKind::DribbleTackled | EventKind::Tackle => {
            format!("{player} is stopped by a tackle.")
        }
        EventKind::Cross => format!("{player} sends a cross into the area."),
        EventKind::ShotOnTarget => format!("{player} gets a shot on target."),
        EventKind::ShotOffTarget => format!("{player} shoots wide."),
        EventKind::ShotBlocked => format!("{player}'s effort is blocked."),
        EventKind::ShotSaved => format!("{player} is denied by the goalkeeper."),
        EventKind::Goal | EventKind::PenaltyGoal | EventKind::ShootoutGoal => {
            format!("GOAL! {player} scores for {team}.")
        }
        EventKind::PenaltyAwarded => format!("Penalty awarded to {team}."),
        EventKind::PenaltyMiss | EventKind::ShootoutMiss => {
            format!("{player} misses the penalty.")
        }
        EventKind::Clearance => format!("{player} clears the danger."),
        EventKind::Foul => format!("{player} commits a foul."),
        EventKind::YellowCard => format!("{player} is shown a yellow card."),
        EventKind::RedCard => format!("{player} is sent off."),
        EventKind::SecondYellow => format!("{player} receives a second yellow card and is sent off."),
        EventKind::Corner => format!("{team} win a corner."),
        EventKind::FreeKick => format!("{team} are awarded a free kick."),
        EventKind::Injury => format!("{player} goes down injured."),
        EventKind::GoalKick => format!("{team} have a goal kick."),
        EventKind::Substitution => format!("{team} make a substitution."),
        EventKind::HalfTime => "The referee blows for half-time.".into(),
        EventKind::SecondHalfStart => "The second half gets underway.".into(),
        EventKind::FullTime => "The referee blows for full-time.".into(),
    };

    format!("{clock} {sentence}")
}

pub fn render_timeline(
    events: &[MatchEvent],
    home_name: &str,
    away_name: &str,
) -> Vec<String> {
    events
        .iter()
        .map(|event| render_event(event, home_name, away_name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use match_core::{MatchPhase};
    use uuid::Uuid;

    #[test]
    fn goal_commentary_uses_recorded_scorer_and_team() {
        let event = MatchEvent {
            id: Uuid::nil(),
            sequence: 0,
            clock_seconds: 31 * 60,
            phase: MatchPhase::FirstHalf,
            kind: EventKind::Goal,
            side: Some(TeamSide::Away),
            primary_player_id: Some("player-9".into()),
            secondary_player_id: None,
            location: None,
            target: None,
            detail: serde_json::json!({}),
        };
        assert_eq!(
            render_event(&event, "Home FC", "Away FC"),
            "31' GOAL! player-9 scores for Away FC."
        );
    }
}
