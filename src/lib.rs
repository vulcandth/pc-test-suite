//! Regression tests for Polished Crystal, running on vibe-emu-core.
#![forbid(unsafe_code)]

pub use anyhow::Result;

mod artifacts;
mod battle;
pub mod dex;
mod emulator;
mod rom;
mod setup;
mod state;
mod team;
mod turn;

pub use battle::{Battle, BattleBuilder};
pub use dex::{
    Ability, Item, Move, Nature, Species, Type, ability, item, moves, nature, species, types,
};
pub use emulator::Emulator;
pub use rom::{Rom, Symbol};
pub use state::{Active, Member, Outcome, Side, Stat, State, Weather};
pub use team::{Mon, Status, Team, mon};
pub use turn::{Action, Turn, switch};

/// Common test vocabulary, including every move and species name.
pub mod prelude {
    pub use crate::{
        Action,
        Action::Continue,
        Battle, Mon, Move, Outcome, Result, Side,
        Side::{Opponent, Player},
        Stat,
        Stat::*,
        Status, Weather, ability, item, mon,
        moves::*,
        nature,
        species::*,
        switch, types,
    };
}
