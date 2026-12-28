//! The test software records a snapshot before the first turn and after each turn.
use crate::{Ability, Emulator, Item, Move, Species, Status, Type};
use anyhow::{Context, Result, bail, ensure};
use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Player,
    Opponent,
}

impl Side {
    /// Get the other side of the battle.
    pub const fn other(self) -> Self {
        match self {
            Self::Player => Self::Opponent,
            Self::Opponent => Self::Player,
        }
    }

    pub(crate) fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Player => ("wBattleMon", "wPlayer", "wParty"),
            Self::Opponent => ("wEnemyMon", "wEnemy", "wOTParty"),
        }
    }

    pub(crate) fn slot(self, emu: &Emulator) -> Result<u8> {
        let label = match self {
            Self::Player => "wCurBattleMon",
            Self::Opponent => "wCurOTMon",
        };
        let n = emu.byte(label)?;
        ensure!(n < 6, "invalid active index {n} in {label}");
        Ok(n + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    Attack,
    Defense,
    Speed,
    SpAttack,
    SpDefense,
    Accuracy,
    Evasion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Rain,
    Sun,
    Sandstorm,
    Hail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Won,
    Lost,
    /// This console reports a draw in a link battle.
    Draw,
    /// The player left the battle.
    Escaped,
    /// The wild target left the battle.
    Fled,
    /// The game ended the contest encounter after the last Park Ball.
    OutOfBalls,
    Caught,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Member {
    pub species: Species,
    pub form: u8,
    pub is_egg: bool,
    pub level: u8,
    pub item: Item,
    pub hp: u16,
    pub max_hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
    pub sp_attack: u16,
    pub sp_defense: u16,
    pub status: Status,
    pub moves: [Move; 4],
    pub remaining_pp: [u8; 4],
    pub pp_up_counts: [u8; 4],
}

impl Member {
    pub(crate) fn read(emu: &Emulator, prefix: &str) -> Result<Self> {
        let byte = |name| emu.byte(&format!("{prefix}{name}"));
        let word = |name| emu.word(&format!("{prefix}{name}"));
        let form = byte("Form")?;
        let species = u16::from(byte("Species")?) | (u16::from(form & 0x20) << 3);
        let item = byte("Item")?;
        let moves = emu.read::<4>(&format!("{prefix}Moves"))?;
        let pp = emu.read::<4>(&format!("{prefix}PP"))?;
        Ok(Self {
            species: Species::from_id(species)
                .with_context(|| format!("unknown species {species} in {prefix}"))?,
            form: form & 0x1f,
            is_egg: form & 0x40 != 0,
            level: byte("Level")?,
            item: Item::from_id(item)
                .with_context(|| format!("unknown item {item} in {prefix}"))?,
            hp: word("HP")?,
            max_hp: word("MaxHP")?,
            attack: word("Attack")?,
            defense: word("Defense")?,
            speed: word("Speed")?,
            sp_attack: word("SpAtk")?,
            sp_defense: word("SpDef")?,
            status: Status::decode(byte("Status")?)?,
            moves: moves.map(|id| Move::from_id(id).expect("all 256 move IDs are defined")),
            remaining_pp: pp.map(|byte| byte & 0x3f),
            pp_up_counts: pp.map(|byte| byte >> 6),
        })
    }

    pub fn fainted(&self) -> bool {
        !self.is_egg && self.hp == 0
    }

    /// Check whether this member is conscious and has hatched.
    pub fn can_battle(&self) -> bool {
        !self.is_egg && self.hp > 0
    }

    /// Get the available power points for a move.
    ///
    /// # Panics
    /// If the member does not have the move, this method causes a panic.
    #[track_caller]
    pub fn pp(&self, movement: Move) -> u8 {
        self.remaining_pp[self.move_index(movement)]
    }

    /// Get the number of PP Ups for a move.
    ///
    /// # Panics
    /// If the member does not have the move, this method causes a panic.
    #[track_caller]
    pub fn pp_ups(&self, movement: Move) -> u8 {
        self.pp_up_counts[self.move_index(movement)]
    }

    #[track_caller]
    fn move_index(&self, movement: Move) -> usize {
        self.moves
            .iter()
            .position(|&m| m == movement)
            .unwrap_or_else(|| panic!("{movement:?} is absent from {:?}", self.moves))
    }
}

// The game clears the substitute flag when the substitute breaks.
// Its HP field can still contain the value from before the last hit.
pub(crate) fn substitute_hp(emu: &Emulator, prefix: &str) -> Result<u16> {
    if emu.byte(&format!("{prefix}SubStatus4"))? & 0x10 == 0 {
        return Ok(0);
    }
    emu.word(&format!("{prefix}SubstituteHP"))
}

/// This record contains the active member and the field data for that side.
/// Use `battle.player().hp` to read the hit points directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active {
    pub member: Member,
    /// The first party slot is 1.
    pub slot: u8,
    /// The stored ability. A fainted user of Neutralizing Gas has `NO_ABILITY`.
    pub ability: Ability,
    pub types: [Type; 2],
    pub spikes: u8,
    pub toxic_spikes: u8,
    pub reflect: u8,
    pub light_screen: u8,
    pub safeguard: u8,
    pub mist: u8,
    pub substitute_hp: u16,
    pub toxic_count: u8,
    pub confusion_turns: u8,
    pub encore_turns: u8,
    pub encored_move: Option<Move>,
    pub disable_turns: u8,
    pub disabled_move: Option<Move>,
    repeat_count: u8,
    /// Consecutive uses of Protect or Endure. The game stores a maximum of six.
    pub protection_count: u8,
    pub perish_count: u8,
    /// End-of-turn checks until release. The last check deals no damage.
    pub wrap_turns: u8,
    pub turns_taken: u8,
    pub substatus: [u8; 4],
    stages: [i8; 7],
}

impl Deref for Active {
    type Target = Member;
    fn deref(&self) -> &Member {
        &self.member
    }
}

impl Active {
    /// The range is −6 to +6. A value of 0 is neutral.
    pub fn stage(&self, stat: Stat) -> i8 {
        self.stages[stat as usize]
    }
    pub fn cursed(&self) -> bool {
        self.substatus[0] & 2 != 0
    }
    pub fn identified(&self) -> bool {
        self.substatus[0] & 8 != 0
    }
    pub fn flash_fire_active(&self) -> bool {
        self.substatus[0] & 0x40 != 0
    }
    pub fn unburdened(&self) -> bool {
        self.substatus[0] & 1 != 0
    }
    pub fn minimized(&self) -> bool {
        self.substatus[1] & 2 != 0
    }
    /// True if this member used Mean Look to prevent the other member from leaving.
    /// Use `check_action` to test a switch.
    pub fn mean_look(&self) -> bool {
        self.substatus[1] & 0x80 != 0
    }
    /// True while Destiny Bond can take the attacker down with this member.
    pub fn destiny_bond(&self) -> bool {
        self.substatus[1] & 0x40 != 0
    }
    pub fn confused(&self) -> bool {
        self.substatus[2] & 0x80 != 0
    }
    pub fn airborne(&self) -> bool {
        self.substatus[2] & 0x40 != 0
    }
    pub fn underground(&self) -> bool {
        self.substatus[2] & 0x20 != 0
    }
    pub fn charging(&self) -> bool {
        self.substatus[2] & 0x10 != 0
    }
    pub fn recharging(&self) -> bool {
        self.substatus[2] & 8 != 0
    }
    /// True during a sequence of Thrash, Outrage, or Petal Dance.
    pub fn rampaging(&self) -> bool {
        self.substatus[2] & 2 != 0
    }
    /// Number of forced attacks that remain in a rampage.
    pub fn rampage_turns(&self) -> u8 {
        if self.rampaging() {
            self.repeat_count
        } else {
            0
        }
    }
    pub fn rolling_out(&self) -> bool {
        self.substatus[2] & 1 != 0
    }
    /// Number of hits in an active Rollout sequence. A completed sequence gives 0.
    pub fn rollout_hits(&self) -> u8 {
        if self.rolling_out() {
            self.repeat_count
        } else {
            0
        }
    }
    pub fn curled(&self) -> bool {
        self.substatus[3] & 1 != 0
    }
    pub fn raging(&self) -> bool {
        self.substatus[3] & 0x40 != 0
    }
    pub fn flinched(&self) -> bool {
        self.substatus[3] & 0x20 != 0
    }
    pub fn seeded(&self) -> bool {
        self.substatus[3] & 0x80 != 0
    }
    pub fn behind_substitute(&self) -> bool {
        self.substatus[3] & 0x10 != 0
    }
    pub fn focused(&self) -> bool {
        self.substatus[3] & 4 != 0
    }
    pub fn transformed(&self) -> bool {
        self.substatus[1] & 0x10 != 0
    }
    /// True while Protect can stop the other action.
    pub fn protected(&self) -> bool {
        self.substatus[0] & (1 << 2) != 0
    }
    /// True while Endure can prevent a knockout from a direct hit.
    pub fn enduring(&self) -> bool {
        self.substatus[0] & (1 << 5) != 0
    }
    pub fn attracted(&self) -> bool {
        self.substatus[0] & 0x80 != 0
    }

    fn read(emu: &Emulator, side: Side) -> Result<Self> {
        let (mon, prefix, _) = side.names();
        let byte = |name| emu.byte(&format!("{prefix}{name}"));
        let ability = byte("Ability")?;
        let types = emu.read::<2>(&format!("{mon}Type1"))?;
        let hazards = byte("Hazards")?;
        let screens = byte("Screens")?;
        let guards = byte("Guards")?;
        let member = Member::read(emu, mon)?;
        // SuppressUserAbilities writes -1 when a Pokémon with Neutralizing Gas faints.
        let ability = if member.fainted() && ability == u8::MAX {
            Ability::NO_ABILITY.id()
        } else {
            ability
        };
        let encore = byte("EncoreCount")?;
        let disable = byte("DisableCount")?;
        // Choice items also use the high bits of EncoreCount.
        let affected = |counter: u8| {
            if counter & 15 == 0 {
                return None;
            }
            let index = (counter >> 4).checked_sub(1)?;
            member
                .moves
                .get(usize::from(index))
                .copied()
                .filter(|&m| m != Move::NO_MOVE)
        };
        let substatus = emu.read::<4>(&format!("{prefix}SubStatus1"))?;
        // The game can keep an old count after the confusion flag clears.
        let confusion_turns = if substatus[2] & 0x80 == 0 {
            0
        } else {
            byte("ConfuseCount")?
        };
        let stages = emu.read::<7>(&format!("{prefix}StatLevels"))?;
        ensure!(
            stages.iter().all(|v| (1..=13).contains(v)),
            "invalid {side:?} stages {stages:?}"
        );
        Ok(Self {
            member,
            slot: side.slot(emu)?,
            ability: Ability::from_id(ability)
                .with_context(|| format!("unknown {side:?} ability {ability}"))?,
            types: [
                Type::from_id(types[0]).context("unknown primary type")?,
                Type::from_id(types[1]).context("unknown secondary type")?,
            ],
            spikes: (hazards >> 4) & 3,
            toxic_spikes: hazards >> 6,
            reflect: screens & 15,
            light_screen: screens >> 4,
            safeguard: guards & 15,
            mist: guards >> 4,
            substitute_hp: substitute_hp(emu, prefix)?,
            toxic_count: byte("ToxicCount")?,
            confusion_turns,
            encore_turns: encore & 15,
            encored_move: affected(encore),
            disable_turns: disable & 15,
            disabled_move: affected(disable),
            repeat_count: byte("RolloutCount")?,
            protection_count: byte("ProtectCount")?,
            perish_count: byte("PerishCount")?,
            // Bit 3 gives the status of Binding Band when the move hit.
            wrap_turns: wrap_count(byte("WrapCount")?),
            turns_taken: byte("TurnsTaken")?,
            substatus,
            stages: stages.map(|v| v as i8 - 7),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub player: Active,
    pub opponent: Active,
    pub weather: Weather,
    pub weather_turns: u8,
    pub trick_room: u8,
    pub outcome: Outcome,
    /// The game counter stops at 255.
    pub turns: u8,
}

impl State {
    pub(crate) fn read(emu: &Emulator, outcome: Outcome) -> Result<Self> {
        Ok(Self {
            player: Active::read(emu, Side::Player)?,
            opponent: Active::read(emu, Side::Opponent)?,
            weather: match emu.byte("wBattleWeather")? {
                0 => Weather::Clear,
                1 => Weather::Rain,
                2 => Weather::Sun,
                3 => Weather::Sandstorm,
                4 => Weather::Hail,
                n => bail!("unknown weather {n}"),
            },
            weather_turns: emu.byte("wWeatherCount")?,
            trick_room: emu.byte("wTrickRoom")?,
            outcome,
            turns: emu.byte("wTotalBattleTurns")?,
        })
    }

    pub fn active(&self, side: Side) -> &Active {
        match side {
            Side::Player => &self.player,
            Side::Opponent => &self.opponent,
        }
    }
}

fn wrap_count(raw: u8) -> u8 {
    // Grip Claw starts at 8. Binding Band sets bit 3 on a shorter count.
    if raw == 8 { 8 } else { raw & 7 }
}

pub(crate) fn party(emu: &Emulator, side: Side, slot: u8) -> Result<Member> {
    let prefix = side.names().2;
    let count = emu.byte(&format!("{prefix}Count"))?;
    ensure!(
        (1..=count).contains(&slot),
        "{side:?} slot {slot} outside 1..={count}"
    );
    Member::read(emu, &format!("{prefix}Mon{slot}"))
}

#[test]
fn the_binding_band_bit_is_separate_from_a_grip_claw_count_of_eight() {
    assert_eq!(wrap_count(0), 0);
    assert_eq!(wrap_count(8), 8);
    for count in 1..=6 {
        assert_eq!(wrap_count(count), count);
        assert_eq!(wrap_count(count | 8), count);
    }
}
