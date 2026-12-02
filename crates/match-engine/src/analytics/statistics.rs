use crate::domain::event::{EventType, MatchEvent};
use crate::domain::model::TeamId;

/// Basic team counters calculated from the canonical match event stream.
///
/// These counters intentionally describe recorded events only. They do not
/// infer possession, pass success, expected goals, or other metrics that
/// require richer event semantics.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TeamStatistics {
    pub passes: u32,
    pub carries: u32,
    pub shots: u32,
    pub goals: u32,
    pub saves: u32,
    pub tackles: u32,
    pub interceptions: u32,
    pub fouls: u32,
    pub corners: u32,
    pub offsides: u32,
    pub substitutions: u32,
}

impl TeamStatistics {
    pub fn from_events(events: &[MatchEvent], team_id: TeamId) -> Self {
        let mut statistics = Self::default();

        for event in events.iter().filter(|event| event.team_id == Some(team_id)) {
            match event.event_type {
                EventType::Pass => statistics.passes += 1,
                EventType::Carry => statistics.carries += 1,
                EventType::Shot => statistics.shots += 1,
                EventType::Goal => {
                    statistics.shots += 1;
                    statistics.goals += 1;
                }
                EventType::Save => statistics.saves += 1,
                EventType::Tackle => statistics.tackles += 1,
                EventType::Interception => statistics.interceptions += 1,
                EventType::Foul => statistics.fouls += 1,
                EventType::Corner => statistics.corners += 1,
                EventType::Offside => statistics.offsides += 1,
                EventType::Substitution => statistics.substitutions += 1,
                EventType::KickOff | EventType::HalfTime | EventType::FullTime => {}
            }
        }

        statistics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::event::MatchPeriod;

    fn event(sequence: u64, team_id: TeamId, event_type: EventType) -> MatchEvent {
        MatchEvent {
            sequence,
            minute: 10,
            period: MatchPeriod::FirstHalf,
            event_type,
            team_id: Some(team_id),
            player_id: None,
            related_player_id: None,
            position: None,
            target_position: None,
            detail: None,
        }
    }

    #[test]
    fn statistics_are_derived_for_only_the_requested_team() {
        let home = TeamId(1);
        let away = TeamId(2);
        let events = vec![
            event(1, home, EventType::Pass),
            event(2, home, EventType::Shot),
            event(3, home, EventType::Goal),
            event(4, away, EventType::Tackle),
        ];

        let home_stats = TeamStatistics::from_events(&events, home);
        let away_stats = TeamStatistics::from_events(&events, away);

        assert_eq!(home_stats.passes, 1);
        assert_eq!(home_stats.shots, 2);
        assert_eq!(home_stats.goals, 1);
        assert_eq!(away_stats.tackles, 1);
        assert_eq!(away_stats.shots, 0);
    }
}
