use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PlayerId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TeamId(pub u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerPosition {
    Goalkeeper,
    CentreBack,
    FullBack,
    DefensiveMidfielder,
    CentralMidfielder,
    AttackingMidfielder,
    Winger,
    Striker,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerAttributes {
    pub passing: u8,
    pub technique: u8,
    pub first_touch: u8,
    pub dribbling: u8,
    pub finishing: u8,
    pub long_shots: u8,
    pub tackling: u8,
    pub marking: u8,
    pub positioning: u8,
    pub vision: u8,
    pub decisions: u8,
    pub composure: u8,
    pub pace: u8,
    pub acceleration: u8,
    pub stamina: u8,
    pub strength: u8,
    pub jumping: u8,
    pub goalkeeping: u8,
    pub handling: u8,
    pub reflexes: u8,
}

impl Default for PlayerAttributes {
    fn default() -> Self {
        Self {
            passing: 10,
            technique: 10,
            first_touch: 10,
            dribbling: 10,
            finishing: 10,
            long_shots: 10,
            tackling: 10,
            marking: 10,
            positioning: 10,
            vision: 10,
            decisions: 10,
            composure: 10,
            pace: 10,
            acceleration: 10,
            stamina: 10,
            strength: 10,
            jumping: 10,
            goalkeeping: 10,
            handling: 10,
            reflexes: 10,
        }
    }
}

impl PlayerAttributes {
    pub fn is_valid(&self) -> bool {
        self.ratings()
            .iter()
            .all(|rating| (1..=20).contains(rating))
    }

    pub fn ratings(&self) -> [u8; 20] {
        [
            self.passing,
            self.technique,
            self.first_touch,
            self.dribbling,
            self.finishing,
            self.long_shots,
            self.tackling,
            self.marking,
            self.positioning,
            self.vision,
            self.decisions,
            self.composure,
            self.pace,
            self.acceleration,
            self.stamina,
            self.strength,
            self.jumping,
            self.goalkeeping,
            self.handling,
            self.reflexes,
        ]
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub shirt_number: u8,
    pub position: PlayerPosition,
    pub attributes: PlayerAttributes,
    pub condition: u8,
}

impl Player {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("player name cannot be empty".to_owned());
        }
        if !(1..=99).contains(&self.shirt_number) {
            return Err(format!("invalid shirt number for {}", self.name));
        }
        if self.condition > 100 {
            return Err(format!(
                "condition must be between 0 and 100 for {}",
                self.name
            ));
        }
        if !self.attributes.is_valid() {
            return Err(format!(
                "attributes must be between 1 and 20 for {}",
                self.name
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Formation {
    pub defenders: u8,
    pub midfielders: u8,
    pub forwards: u8,
}

impl Formation {
    pub fn validate(&self) -> Result<(), String> {
        let outfield_players =
            u16::from(self.defenders) + u16::from(self.midfielders) + u16::from(self.forwards);
        if outfield_players != 10 {
            return Err("outfield formation must contain exactly ten players".to_owned());
        }
        if self.defenders == 0 || self.midfielders == 0 || self.forwards == 0 {
            return Err("formation must include defenders, midfielders, and forwards".to_owned());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mentality {
    VeryCautious,
    Cautious,
    Balanced,
    Attacking,
    VeryAttacking,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PassingStyle {
    Short,
    Mixed,
    Direct,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PressingIntensity {
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tactics {
    pub formation: Formation,
    pub mentality: Mentality,
    pub passing_style: PassingStyle,
    pub pressing: PressingIntensity,
    pub tempo: u8,
    pub width: u8,
    pub defensive_line: u8,
}

impl Default for Tactics {
    fn default() -> Self {
        Self {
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
        }
    }
}

impl Tactics {
    pub fn validate(&self) -> Result<(), String> {
        self.formation.validate()?;
        for (name, value) in [
            ("tempo", self.tempo),
            ("width", self.width),
            ("defensive line", self.defensive_line),
        ] {
            if !(1..=20).contains(&value) {
                return Err(format!("{name} must be between 1 and 20"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Team {
    pub id: TeamId,
    pub name: String,
    pub squad: Vec<Player>,
    pub starting_xi: Vec<PlayerId>,
    pub tactics: Tactics,
}

impl Team {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("team name cannot be empty".to_owned());
        }
        if self.squad.len() < 11 {
            return Err(format!("{} must have at least eleven players", self.name));
        }

        let mut player_ids = HashSet::new();
        let mut shirt_numbers = HashSet::new();
        for player in &self.squad {
            player.validate()?;
            if !player_ids.insert(player.id) {
                return Err(format!("duplicate player id in {}", self.name));
            }
            if !shirt_numbers.insert(player.shirt_number) {
                return Err(format!("duplicate shirt number in {}", self.name));
            }
        }

        let starters: HashSet<PlayerId> = self.starting_xi.iter().copied().collect();
        if self.starting_xi.len() != 11 || starters.len() != 11 {
            return Err(format!(
                "{} must have exactly eleven unique starters",
                self.name
            ));
        }
        if starters.iter().any(|id| !player_ids.contains(id)) {
            return Err(format!(
                "{} starting eleven contains a player outside the squad",
                self.name
            ));
        }

        let goalkeeper_count = self
            .starting_xi
            .iter()
            .filter_map(|id| self.squad.iter().find(|player| player.id == *id))
            .filter(|player| player.position == PlayerPosition::Goalkeeper)
            .count();
        if goalkeeper_count != 1 {
            return Err(format!(
                "{} starting eleven must contain exactly one goalkeeper",
                self.name
            ));
        }

        self.tactics.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_attributes_are_valid() {
        assert!(PlayerAttributes::default().is_valid());
    }

    #[test]
    fn formation_requires_ten_outfield_players() {
        let valid = Formation {
            defenders: 4,
            midfielders: 3,
            forwards: 3,
        };
        let invalid = Formation {
            defenders: 4,
            midfielders: 4,
            forwards: 3,
        };
        assert!(valid.validate().is_ok());
        assert!(invalid.validate().is_err());
    }
}
