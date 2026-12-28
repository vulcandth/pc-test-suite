//! The regression tests for Polished Crystal use the `vibe-emu-core` emulator.
#![forbid(unsafe_code)]

pub use anyhow::Result;

mod artifacts;
mod bag;
mod battle;
pub mod dex;
mod emulator;
mod messages;
mod rom;
mod setup;
mod state;
mod team;
mod turn;

pub use bag::{ItemUse, use_item};
pub use battle::{Battle, BattleBuilder, Evolution, TimeOfDay};
pub use dex::{
    Ability, Item, Move, Nature, Species, Type, ability, item, moves, nature, species, types,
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
        Action::{Continue, Run},
        Battle, Evolution, Item, ItemUse, Messages, Mon, Move, Outcome, Result, Side,
        Side::{Opponent, Player},
        Stat,
        Stat::*,
        Status, TimeOfDay, Weather, WildLocation, ability, form, item, mon,
        moves::*,
        nature,
        species::*,
        switch, types, use_item,
    };
}
