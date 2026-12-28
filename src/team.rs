use crate::dex::{Ability, Item, Move, Nature, Species, item, moves, nature, species};
use anyhow::{Result, ensure};

/// The sleep counter uses the engine's raw remaining-turn value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Healthy,
    Sleep(u8),
    Poison,
    Burn,
    Freeze,
    Paralysis,
    Toxic,
}

impl Status {
    pub(crate) fn encode(self) -> Result<u8> {
        Ok(match self {
            Self::Healthy => 0,
            Self::Sleep(n) => {
                ensure!((1..=7).contains(&n), "sleep count must be 1..=7");
                n
            }
            Self::Poison => 8,
            Self::Burn => 16,
            Self::Freeze => 32,
            Self::Paralysis => 64,
            Self::Toxic => 0x88,
        })
    }

    pub(crate) fn decode(byte: u8) -> Result<Self> {
        Ok(match byte {
            0 => Self::Healthy,
            1..=7 => Self::Sleep(byte),
            8 => Self::Poison,
            16 => Self::Burn,
            32 => Self::Freeze,
            64 => Self::Paralysis,
            0x88 => Self::Toxic,
            _ => anyhow::bail!("invalid status byte {byte:#04x}"),
        })
    }
}

/// A party member. Move sets are deliberate fixtures and may ignore learnsets.
#[derive(Debug, Clone)]
#[must_use]
pub struct Mon {
    pub(crate) species: Species,
    pub(crate) moves: Vec<Move>,
    pub(crate) level: u8,
    pub(crate) item: Item,
    pub(crate) ability: Option<Ability>,
    pub(crate) nature: Nature,
    pub(crate) hp: Option<u16>,
    pub(crate) status: Status,
    pub(crate) form: u8,
    pub(crate) female: bool,
    pub(crate) dvs: [u8; 6],
    pub(crate) evs: [u8; 6],
    pub(crate) happiness: u8,
    pub(crate) pp: Vec<(Move, u8)>,
}

/// Defaults to level 50, full health and PP, Hardy, first ability, 15 DVs, 0 EVs.
pub fn mon(species: Species, moves: impl Into<Vec<Move>>) -> Mon {
    Mon {
        species,
        moves: moves.into(),
        level: 50,
        item: item::NO_ITEM,
        ability: None,
        nature: nature::HARDY,
        hp: None,
        status: Status::Healthy,
        form: 1,
        female: false,
        dvs: [15; 6],
        evs: [0; 6],
        happiness: 70,
        pp: vec![],
    }
}

macro_rules! setters {
    ($( $(#[$attr:meta])* $field:ident: $ty:ty, )*) => {$(
        $(#[$attr])*
        pub fn $field(mut self, value: $ty) -> Self {
            self.$field = value;
            self
        }
    )*};
}

impl Mon {
    setters! {
        level: u8,
        item: Item,
        nature: Nature,
        status: Status,
        /// The low five form bits. Use 1 for the ordinary form.
        form: u8,
        female: bool,
        /// In game order (HP, Attack, Defense, Speed, Sp. Atk, Sp. Def).
        dvs: [u8; 6],
        /// In the same order as DVs. The suite uses modern EVs.
        evs: [u8; 6],
        happiness: u8,
    }

    /// Must be a possible ability for the selected species and form in this ROM.
    pub fn ability(mut self, ability: Ability) -> Self {
        self.ability = Some(ability);
        self
    }

    /// Current HP, checked against the game's calculated maximum.
    pub fn hp(mut self, hp: u16) -> Self {
        self.hp = Some(hp);
        self
    }

    /// Override the starting PP of one move. Zero is allowed.
    pub fn pp(mut self, movement: Move, amount: u8) -> Self {
        self.pp.push((movement, amount));
        self
    }

    fn validate(&self) -> Result<()> {
        ensure!(self.species != species::EGG, "an egg cannot battle");
        ensure!((1..=100).contains(&self.level), "level must be 1..=100");
        ensure!((1..=31).contains(&self.form), "form must be 1..=31");
        ensure!(self.hp != Some(0), "starting HP must be positive");
        ensure!(
            self.dvs.iter().all(|&dv| dv <= 15),
            "each DV must be 0..=15"
        );
        ensure!(
            self.evs.iter().all(|&ev| ev <= 252)
                && self.evs.iter().map(|&n| u16::from(n)).sum::<u16>() <= 510,
            "EVs exceed 252 per stat or 510 total"
        );
        self.status.encode()?;
        ensure!(
            (1..=4).contains(&self.moves.len()),
            "give {:?} 1..=4 moves",
            self.species
        );
        for (i, &movement) in self.moves.iter().enumerate() {
            ensure!(
                !matches!(movement, moves::NO_MOVE | moves::STRUGGLE),
                "invalid starting move {movement:?}"
            );
            ensure!(
                !self.moves[..i].contains(&movement),
                "duplicate move {movement:?}"
            );
        }
        for (i, &(movement, _)) in self.pp.iter().enumerate() {
            ensure!(
                self.moves.contains(&movement),
                "PP override for absent move {movement:?}"
            );
            ensure!(
                !self.pp[..i].iter().any(|p| p.0 == movement),
                "duplicate PP override for {movement:?}"
            );
        }
        Ok(())
    }
}

/// A single mon, a fixed array or a vector may be passed wherever a team is needed.
#[derive(Debug, Clone)]
pub struct Team(pub(crate) Vec<Mon>);

impl From<Mon> for Team {
    fn from(mon: Mon) -> Self {
        Self(vec![mon])
    }
}

impl<const N: usize> From<[Mon; N]> for Team {
    fn from(mons: [Mon; N]) -> Self {
        Self(mons.into())
    }
}

impl From<Vec<Mon>> for Team {
    fn from(mons: Vec<Mon>) -> Self {
        Self(mons)
    }
}

impl Team {
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            (1..=6).contains(&self.0.len()),
            "each team needs 1..=6 members"
        );
        for mon in &self.0 {
            mon.validate()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use moves::*;
    use species::*;

    #[test]
    fn supports_six_party_members() {
        assert!(Team::from(vec![mon(EEVEE, [TACKLE]); 6]).validate().is_ok());
    }

    #[test]
    fn rejects_oversized_teams() {
        assert!(
            Team::from(vec![mon(EEVEE, [TACKLE]); 7])
                .validate()
                .is_err()
        );
    }

    #[test]
    fn rejects_duplicate_moves() {
        assert!(mon(EEVEE, [TACKLE, TACKLE]).validate().is_err());
    }

    #[test]
    fn rejects_pp_for_a_missing_move() {
        assert!(mon(EEVEE, [TACKLE]).pp(GROWL, 2).validate().is_err());
    }

    #[test]
    fn toxic_includes_the_poison_flag() {
        assert_eq!(Status::Toxic.encode().unwrap(), 0x88);
    }

    #[test]
    fn all_valid_status_bytes_round_trip() {
        for byte in [0, 1, 2, 3, 4, 5, 6, 7, 8, 16, 32, 64, 136] {
            assert_eq!(Status::decode(byte).unwrap().encode().unwrap(), byte);
        }
    }
}
