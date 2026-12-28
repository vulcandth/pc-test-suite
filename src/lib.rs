//! The regression tests for Polished Crystal use the `vibe-emu-core` emulator.
#![forbid(unsafe_code)]

pub use anyhow::Result;

mod artifacts;
mod battle;
pub mod dex;
mod emulator;
mod messages;
mod rom;
mod setup;
mod state;
mod team;
mod turn;

pub use battle::{Battle, BattleBuilder, Evolution, TimeOfDay};
pub use dex::{
    Ability, Item, Move, Nature, Species, Type, ability, item, moves, nature, species, types,
};
pub use emulator::Emulator;
pub use messages::Messages;
pub use rom::{Rom, Symbol};
pub use state::{Active, Member, Outcome, Side, Stat, State, Weather};
pub use team::{Mon, Status, Team, mon};
pub use turn::{Action, Turn, switch};

/// This module gives access to the test types, species names, and move names.
pub mod prelude {
    pub use crate::{
        Action,
        Action::Continue,
        Battle, Evolution, Messages, Mon, Move, Outcome, Result, Side,
        Side::{Opponent, Player},
        Stat,
        Stat::*,
        Status, TimeOfDay, Weather, ability, item, mon,
        moves::*,
        nature,
        species::*,
        switch, types,
    };
}
