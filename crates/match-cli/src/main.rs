use touchline_match_engine::{
    Formation, MatchEngine, Mentality, PassingStyle, Player, PlayerAttributes, PlayerId,
    PlayerPosition, PressingIntensity, Tactics, Team, TeamId,
};

fn sample_team(id: TeamId, name: &str, offset: u16) -> Team {
    let positions = [
        PlayerPosition::Goalkeeper,
        PlayerPosition::FullBack,
        PlayerPosition::CentreBack,
        PlayerPosition::CentreBack,
        PlayerPosition::FullBack,
        PlayerPosition::CentralMidfielder,
        PlayerPosition::DefensiveMidfielder,
        PlayerPosition::CentralMidfielder,
        PlayerPosition::Winger,
        PlayerPosition::Striker,
        PlayerPosition::Winger,
    ];

    let squad: Vec<Player> = positions
        .iter()
        .enumerate()
        .map(|(index, position)| Player {
            id: PlayerId(offset + index as u16 + 1),
            name: format!("{name} Player {}", index + 1),
            shirt_number: index as u8 + 1,
            position: *position,
            attributes: PlayerAttributes::default(),
            condition: 100,
        })
        .collect();

    let starting_xi = squad.iter().map(|player| player.id).collect();

    Team {
        id,
        name: name.to_owned(),
        squad,
        starting_xi,
        tactics: Tactics {
            formation: Formation {
                defenders: 4,
                midfielders: 3,
                forwards: 3,
            },
            mentality: Mentality::Balanced,
            passing_style: PassingStyle::Mixed,
            pressing: PressingIntensity::Medium,
            tempo: 10,
            width: 10,
            defensive_line: 10,
        },
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let home = sample_team(TeamId(1), "Northbridge FC", 0);
    let away = sample_team(TeamId(2), "Riverside United", 100);

    let mut session = MatchEngine::create_session(1, home, away, 2026)?;
    session.start()?;

    println!("Touchline Genius Match Engine");
    println!(
        "{} vs {}",
        session.home_team().name,
        session.away_team().name
    );
    println!("Match status: {:?}", session.status());
    println!("Kick-off event recorded: {}", session.events().len());
    println!("Seed: {}", session.seed());
    println!("Score: {} - {}", session.score().home, session.score().away);
    println!("Gameplay simulation is the next implementation stage.");

    Ok(())
}
