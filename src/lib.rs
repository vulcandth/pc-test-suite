//! The regression tests for Polished Crystal use the `vibe-emu-core` emulator.
#![forbid(unsafe_code)]

pub use anyhow::Result;

mod ai;
mod artifacts;
mod bag;
mod battle;
pub mod dex;
mod emulator;
mod learn;
mod messages;
mod rom;
mod setup;
mod state;
mod team;
mod turn;

pub use bag::{ItemUse, use_item};
pub use battle::{Battle, BattleBuilder, BattleStyle, Evolution, TimeOfDay};
pub use dex::{
    Ability, Item, Move, Nature, Species, Trainer, Type, ability, item, moves, nature, species,
    trainer, types,
};
/// The values for regional forms come from the game constants.
pub mod form {
    pub const PLAIN: u8 = 1;
    pub const ALOLAN: u8 = 2;
    pub const GALARIAN: u8 = 3;
    pub const HISUIAN: u8 = 4;
    pub const PALDEAN: u8 = 5;
    pub const BLOODMOON: u8 = 2;
    pub const ARMORED: u8 = 2;
}

pub use emulator::Emulator;
pub use messages::Messages;
pub use rom::{Rom, Symbol};
pub use setup::WildLocation;
pub use state::{Active, Member, Outcome, Side, Stat, State, Weather};
pub use team::{Mon, Status, Team, mon};
pub use turn::{Action, Turn, switch};

/// This module gives access to the test types, species names, and move names.
pub mod prelude {
    pub use crate::{
        Ability, Action,
        Action::{Auto, Continue, Forfeit, Run},
        Battle, BattleStyle, Evolution, Item, ItemUse, Messages, Mon, Move, Outcome, Result, Side,
        Side::{Opponent, Player},
        Species, Stat,
        Stat::*,
        Status, TimeOfDay, Trainer, Weather, WildLocation, ability, form, item, mon,
        moves::*,
        nature,
        species::*,
        switch, trainer, types, use_item,
    };
}
