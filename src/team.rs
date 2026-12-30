use crate::dex::{Ability, Item, Move, Nature, Species, item, moves, nature, species};
use anyhow::{Result, ensure};

/// The sleep counter gives the value from the game before the next turn.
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

/// Each party member can have moves that the species cannot usually learn.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Mon {
    pub(crate) species: Species,
    nickname: Option<String>,
    pub(crate) egg: bool,
    pub(crate) moves: Vec<Move>,
    pub(crate) level: u8,
    pub(crate) xp_to_next: Option<u32>,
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
    pp: Vec<(Move, u8)>,
    pp_ups: Vec<(Move, u8)>,
}

/// Make a member at level 50 with maximum HP and PP.
/// The defaults are Hardy, the first ability, 15 DVs, and 0 EVs.
pub fn mon(species: Species, moves: impl Into<Vec<Move>>) -> Mon {
    Mon {
        species,
        nickname: None,
        egg: false,
        moves: moves.into(),
        level: 50,
        xp_to_next: None,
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
        pp_ups: vec![],
    }
}

/// Make an Egg for a reserve slot. Specify the species that will hatch.
pub fn egg(species: Species, moves: impl Into<Vec<Move>>) -> Mon {
    Mon {
        egg: true,
        level: 1,
        hp: Some(0),
        ..mon(species, moves)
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
    /// Use 1 to 10 letters, digits, spaces, periods, hyphens, question marks or exclamation marks.
    pub fn nickname(mut self, name: impl Into<String>) -> Self {
        self.nickname = Some(name.into());
        self
    }

    pub(crate) fn encoded_nickname(&self) -> Result<Option<[u8; 11]>> {
        let Some(name) = &self.nickname else {
            return Ok(None);
        };
        ensure!(!self.egg, "an Egg cannot have a nickname");
        ensure!(
            !name.trim().is_empty() && name.len() <= 10,
            "a nickname needs 1 to 10 characters"
        );
        let mut tiles = [0x53; 11]; // End marker in constants/charmap.asm.
        for (tile, ch) in tiles.iter_mut().zip(name.bytes()) {
            *tile = match ch {
                b'A'..=b'Z' => 0x80 + (ch - b'A'),
                b'a'..=b'z' => 0xa0 + (ch - b'a'),
                b'0'..=b'9' => 0xe0 + (ch - b'0'),
                b' ' => 0x7f,
                b'.' => 0x9c,
                b'?' => 0x9e,
                b'!' => 0x9f,
                b'-' => 0xbc,
                _ => anyhow::bail!("unsupported character in nickname {name:?}"),
            }
        }
        Ok(Some(tiles))
    }

    setters! {
        level: u8,
        item: Item,
        nature: Nature,
        status: Status,
        /// Use 1 for the usual form. The game uses the low five bits.
        form: u8,
        female: bool,
        /// Specify HP, Attack, Defense, Speed, Special Attack, and Special Defense in this order.
        dvs: [u8; 6],
        /// Use the same order as the DVs. The default total limit is 510.
        evs: [u8; 6],
        happiness: u8,
    }

    /// Set the number of experience points necessary for the next level.
    /// Use `xp_to_next(1)` to test a level increase after one knockout.
    pub fn xp_to_next(mut self, points: u32) -> Self {
        self.xp_to_next = Some(points);
        self
    }

    /// Use an ability that the species and form can have in this game.
    pub fn ability(mut self, ability: Ability) -> Self {
        self.ability = Some(ability);
        self
    }

    /// Set the initial HP. Use 0 for a reserve that has fainted.
    /// The game calculates the maximum HP.
    pub fn hp(mut self, hp: u16) -> Self {
        self.hp = Some(hp);
        self
    }

    /// Set the initial PP for one move. You can use zero.
    pub fn pp(mut self, movement: Move, amount: u8) -> Self {
        self.pp.push((movement, amount));
        self
    }

    /// Set the number of PP Ups for a move. Use a value from 0 to 3.
    /// Without a PP override, the move starts at its new maximum.
    pub fn pp_ups(mut self, movement: Move, count: u8) -> Self {
        self.pp_ups.push((movement, count));
        self
    }

    pub(crate) fn initial_pp(&self, movement: Move, base: u8) -> Result<u8> {
        let value = |entries: &[(Move, u8)]| {
            entries
                .iter()
                .find(|entry| entry.0 == movement)
                .map(|entry| entry.1)
        };
        ensure!(
            (1..=63).contains(&base),
            "{movement:?} has invalid base PP {base}"
        );
        let ups = value(&self.pp_ups).unwrap_or(0);
        // Two bits store the PP Up count. A move with 40 base PP can have 61 PP.
        let maximum = base + (base / 5).min(7) * ups;
        let amount = value(&self.pp).unwrap_or(maximum);
        ensure!(
            amount <= maximum && maximum <= 63,
            "{movement:?} has {maximum} maximum PP, got {amount}"
        );
        Ok(amount | (ups << 6))
    }

    fn validate(&self) -> Result<()> {
        self.encoded_nickname()?;
        ensure!(
            self.species != species::EGG,
            "use egg with the species that will hatch"
        );
        if self.egg {
            ensure!(
                self.level == 1 && self.xp_to_next.is_none(),
                "an Egg must start at level 1 without an experience override"
            );
            ensure!(
                self.hp == Some(0) && self.status == Status::Healthy,
                "an Egg must have zero HP and no status condition"
            );
            ensure!(self.item == item::NO_ITEM, "an Egg cannot hold an item");
        }
        ensure!((1..=100).contains(&self.level), "level must be 1..=100");
        if let Some(points) = self.xp_to_next {
            ensure!(self.level < 100, "level 100 has no next level");
            ensure!(points > 0, "xp_to_next must be positive");
        }
        ensure!((1..=31).contains(&self.form), "form must be 1..=31");
        ensure!(
            self.hp != Some(0) || self.status == Status::Healthy,
            "a fainted member cannot have a status condition"
        );
        ensure!(
            self.dvs.iter().all(|&dv| dv <= 15),
            "each DV must be 0..=15"
        );
        ensure!(
            self.evs.iter().all(|&ev| ev <= 252),
            "EVs exceed 252 per stat"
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
        for (name, entries) in [("PP", &self.pp), ("PP Up", &self.pp_ups)] {
            for (i, &(movement, _)) in entries.iter().enumerate() {
                ensure!(
                    self.moves.contains(&movement),
                    "{name} override for absent move {movement:?}"
                );
                ensure!(
                    !entries[..i].iter().any(|entry| entry.0 == movement),
                    "duplicate {name} override for {movement:?}"
                );
            }
        }
        for &(movement, count) in &self.pp_ups {
            ensure!(
                count <= 3,
                "{movement:?} can have up to 3 PP Ups, got {count}"
            );
        }
        Ok(())
    }
}

/// Use one member, an array, or a vector to specify a team.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub(crate) fn validate(&self, effort: crate::Effort) -> Result<()> {
        ensure!(
            (1..=6).contains(&self.0.len()),
            "each team needs 1..=6 members"
        );
        ensure!(!self.0[0].egg, "an Egg cannot lead a team");
        ensure!(self.0[0].hp != Some(0), "the lead must have at least 1 HP");
        self.validate_members(effort)
    }

    pub(crate) fn validate_trade(&self) -> Result<()> {
        ensure!(
            (1..=6).contains(&self.0.len()),
            "each team needs 1..=6 members"
        );
        ensure!(
            self.0.iter().any(|mon| !mon.egg && mon.hp != Some(0)),
            "a trade party needs a member that can battle"
        );
        self.validate_members(crate::Effort::Modern)
    }

    fn validate_members(&self, effort: crate::Effort) -> Result<()> {
        for mon in &self.0 {
            mon.validate()?;
            if effort == crate::Effort::Modern {
                ensure!(
                    mon.evs.iter().map(|&n| u16::from(n)).sum::<u16>() <= 510,
                    "EVs exceed 510 total"
                );
            }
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
    fn a_ten_character_nickname_keeps_its_end_marker() {
        let user = mon(EEVEE, [TACKLE]).nickname("AbC 19-.?!");
        let tiles = user.encoded_nickname().unwrap().unwrap();
        assert_eq!(tiles[10], 0x53);
        assert_eq!(crate::messages::decode(&tiles[..10]), "AbC 19-.?!");
    }

    #[test]
    fn invalid_names_cannot_overwrite_the_next_record() {
        for name in ["", " ", "Egg@", "ABCDEFGHIJK"] {
            assert!(mon(EEVEE, [TACKLE]).nickname(name).validate().is_err());
        }
        assert!(egg(EEVEE, [TACKLE]).nickname("Hatch").validate().is_err());
    }

    #[test]
    fn a_trade_party_can_have_a_fainted_lead_if_a_reserve_can_battle() {
        let team = Team::from([mon(EEVEE, [SPLASH]).hp(0), mon(PIKACHU, [TACKLE])]);
        assert!(team.validate_trade().is_ok());
        assert!(team.validate(crate::Effort::Modern).is_err());
    }

    #[test]
    fn a_trade_party_cannot_contain_only_eggs_and_fainted_members() {
        let team = Team::from([egg(EEVEE, [SPLASH]), mon(PIKACHU, [TACKLE]).hp(0)]);
        assert!(team.validate_trade().is_err());
    }

    #[test]
    fn three_pp_ups_allow_61_pp_for_splash() {
        let user = mon(EEVEE, [SPLASH]).pp_ups(SPLASH, 3);
        assert!(user.validate().is_ok());
        assert_eq!(user.initial_pp(SPLASH, 40).unwrap(), 0xc0 | 61);
    }

    #[test]
    fn four_pp_ups_are_invalid() {
        assert!(mon(EEVEE, [TACKLE]).pp_ups(TACKLE, 4).validate().is_err());
    }

    #[test]
    fn pp_ups_need_a_known_move() {
        assert!(mon(EEVEE, [TACKLE]).pp_ups(SPLASH, 1).validate().is_err());
    }

    #[test]
    fn duplicate_pp_up_counts_are_invalid() {
        assert!(
            mon(EEVEE, [TACKLE])
                .pp_ups(TACKLE, 1)
                .pp_ups(TACKLE, 2)
                .validate()
                .is_err()
        );
    }

    #[test]
    fn zero_pp_keeps_the_pp_up_count() {
        let user = mon(EEVEE, [SPLASH]).pp(SPLASH, 0).pp_ups(SPLASH, 2);
        assert_eq!(user.initial_pp(SPLASH, 40).unwrap(), 0x80);
    }

    #[test]
    fn a_pp_override_cannot_exceed_the_increased_limit() {
        let user = mon(EEVEE, [SPLASH]).pp_ups(SPLASH, 2).pp(SPLASH, 55);
        assert!(user.initial_pp(SPLASH, 40).is_err());
    }

    #[test]
    fn a_bad_rom_value_cannot_overflow_the_pp_calculation() {
        let user = mon(EEVEE, [SPLASH]).pp_ups(SPLASH, 3);
        for base in [0, 64, 255] {
            assert!(user.initial_pp(SPLASH, base).is_err());
        }
    }

    #[test]
    fn supports_six_party_members() {
        assert!(
            Team::from(vec![mon(EEVEE, [TACKLE]); 6])
                .validate(crate::Effort::Modern)
                .is_ok()
        );
    }

    #[test]
    fn a_reserve_can_start_at_zero_hp() {
        let team = Team::from([mon(EEVEE, [TACKLE]), mon(MEW, [SPLASH]).hp(0)]);
        assert!(team.validate(crate::Effort::Modern).is_ok());
    }

    #[test]
    fn an_egg_is_valid_only_in_a_reserve_slot() {
        let member = egg(TEDDIURSA, [TACKLE]);
        let user = mon(MEW, [TACKLE]);
        let valid = Team::from([user.clone(), member.clone()]);
        assert!(valid.validate(crate::Effort::Modern).is_ok());
        let invalid = Team::from([member, user]);
        assert!(invalid.validate(crate::Effort::Modern).is_err());
    }

    #[test]
    fn an_egg_cannot_hold_an_item() {
        assert!(
            egg(TEDDIURSA, [TACKLE])
                .item(item::ORAN_BERRY)
                .validate()
                .is_err()
        );
    }

    #[test]
    fn an_egg_cannot_start_with_positive_hp() {
        assert!(egg(TEDDIURSA, [TACKLE]).hp(1).validate().is_err());
    }

    #[test]
    fn an_egg_cannot_have_a_status_condition() {
        assert!(
            egg(TEDDIURSA, [TACKLE])
                .status(Status::Burn)
                .validate()
                .is_err()
        );
    }

    #[test]
    fn an_egg_cannot_use_a_different_level() {
        assert!(egg(TEDDIURSA, [TACKLE]).level(2).validate().is_err());
    }

    #[test]
    fn a_fainted_lead_is_invalid() {
        let team = Team::from([mon(EEVEE, [TACKLE]).hp(0), mon(MEW, [SPLASH])]);
        assert!(team.validate(crate::Effort::Modern).is_err());
    }

    #[test]
    fn rejects_oversized_teams() {
        assert!(
            Team::from(vec![mon(EEVEE, [TACKLE]); 7])
                .validate(crate::Effort::Modern)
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
    fn rejects_zero_distance_to_next_level() {
        assert!(mon(EEVEE, [TACKLE]).xp_to_next(0).validate().is_err());
    }

    #[test]
    fn level_cap_has_no_next_level() {
        assert!(
            mon(EEVEE, [TACKLE])
                .level(100)
                .xp_to_next(1)
                .validate()
                .is_err()
        );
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
