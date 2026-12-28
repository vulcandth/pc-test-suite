//! Game options for battle tests.
use crate::Evolution;

/// The limit for effort values (EVs) in the stat calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Effort {
    /// EVs have no effect on stats.
    Off = 0,
    /// Each stat can have up to 252 EVs.
    Classic = 1,
    /// Each stat can have up to 252 EVs. The total limit is 510.
    #[default]
    Modern = 2,
}

/// Select how the game awards experience points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Experience {
    #[default]
    Off,
    /// The level of the recipient does not change the award.
    Fixed,
    /// The game adjusts the award for the level of the recipient.
    Scaled,
}

/// Select the battle rules. The Tower uses the Set style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BattleFormat {
    #[default]
    Standard,
    Inverse,
    Tower,
}

/// The game counts days from Sunday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Weekday {
    #[default]
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

/// Select a daily weather report for the map. The game determines the battle weather.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Forecast {
    Overcast,
    Rain,
    Thunderstorm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rules {
    pub format: BattleFormat,
    pub map: Option<crate::Map>,
    pub day: Weekday,
    pub forecast: Option<Forecast>,
    pub abilities: bool,
    pub natures: bool,
    pub perfect_dvs: bool,
    pub affection: bool,
    pub move_split: bool,
    pub effort: Effort,
    pub experience: Experience,
    pub evolution: Evolution,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            format: BattleFormat::Standard,
            map: None,
            day: Weekday::Sunday,
            forecast: None,
            abilities: true,
            natures: true,
            perfect_dvs: false,
            affection: false,
            move_split: true,
            effort: Effort::Modern,
            experience: Experience::Off,
            evolution: Evolution::AfterBattle,
        }
    }
}

impl Rules {
    // The two bytes correspond to wInitialOptions and wInitialOptions2.
    pub(crate) fn options(self) -> [u8; 2] {
        let first = u8::from(self.natures)
            | (u8::from(self.abilities) << 1)
            | (u8::from(self.perfect_dvs) << 3)
            | (u8::from(self.affection) << 5)
            | (u8::from(self.experience == Experience::Scaled) << 6)
            | (u8::from(self.move_split) << 7);
        let second = self.effort as u8
            | (u8::from(self.experience == Experience::Off) << 2)
            | (u8::from(self.evolution == Evolution::DuringBattle) << 4);
        [first, second]
    }
}

#[test]
fn default_options_preserve_the_reference_battle() {
    assert_eq!(Rules::default().options(), [0x83, 0x06]);
}

#[test]
fn scaled_experience_can_use_evolution_during_battle() {
    let rules = Rules {
        experience: Experience::Scaled,
        evolution: Evolution::DuringBattle,
        ..Rules::default()
    };
    assert_eq!(rules.options(), [0xc3, 0x12]);
}
