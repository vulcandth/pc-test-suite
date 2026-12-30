//! The regression tests for Polished Crystal use the `vibe-emu-core` emulator.
#![forbid(unsafe_code)]

pub use anyhow::Result;

mod ai;
mod artifacts;
mod bag;
mod battle;
mod capture;
pub mod dex;
mod emulator;
mod learn;
mod link;
mod messages;
mod rom;
mod rules;
mod setup;
mod state;
mod team;
mod turn;

pub use bag::{ItemUse, use_item};
pub use battle::{
    Battle, BattleBuilder, BattleStyle, Evolution, Roamer, SafariAction, SafariBattle, SafariState,
    SafariTurn, TimeOfDay,
};
pub use capture::{Capture, Registration};
pub use dex::{
    Ability, Item, Map, Move, Nature, Species, Trainer, Type, ability, item, map, moves, nature,
    species, trainer, types,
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
    pub const SPIKY_EARED: u8 = 2;
}

pub use emulator::Emulator;
pub use link::{
    CableClub, LinkAction, LinkBattle, LinkBattleBuilder, LinkByte, LinkExchange, LinkRandom,
    LinkRequest, LinkRoom, LinkScore, LinkStatus, LinkTrade, LinkTradeBuilder, LinkTurn, LinkView,
    TradeDecision, TradeExchange, TradeMon, TradeResult, TradeSignal, TradeView,
};
pub use messages::Messages;
pub use rom::{Rom, Symbol};
pub use rules::{BattleFormat, Effort, Experience, Forecast, Weekday};
pub use setup::{WildKind, WildLocation};
pub use state::{Active, Member, Outcome, Side, Stat, State, Weather};
pub use team::{Mon, Status, Team, egg, mon};
pub use turn::{
    AccuracyCheck, Action, EscapeCheck, FightMenu, Hit, MoveOrder, MoveRestriction, RewardCheck,
    Survival, Turn, switch,
};

/// This module gives access to the test types, species names, and move names.
pub mod prelude {
    pub use crate::{
        Ability, AccuracyCheck, Action,
        Action::{Auto, Continue, Fight, Forfeit, ParkBall, Run},
        Active, Battle, BattleBuilder, BattleFormat, BattleStyle, CableClub, Capture, Effort,
        EscapeCheck, Evolution, Experience, FightMenu, Forecast, Hit, Item, ItemUse, LinkAction,
        LinkBattle, LinkBattleBuilder, LinkByte, LinkExchange, LinkRandom, LinkRequest, LinkRoom,
        LinkScore, LinkStatus, LinkTrade, LinkTradeBuilder, LinkTurn, LinkView, Map, Messages, Mon,
        Move, MoveOrder, MoveRestriction, Nature, Outcome, Registration, Result, RewardCheck,
        Roamer, SafariAction, SafariBattle, SafariState, SafariTurn, Side,
        Side::{Opponent, Player},
        Species, Stat,
        Stat::*,
        State, Status, Survival, Team, TimeOfDay, TradeDecision, TradeExchange, TradeMon,
        TradeResult, TradeSignal, TradeView, Trainer, Turn, Type, Weather, Weekday, WildKind,
        WildLocation, ability, egg, form, item, map, mon,
        moves::*,
        nature,
        species::*,
        switch, trainer, types, use_item,
    };
}
