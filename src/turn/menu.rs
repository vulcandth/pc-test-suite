//! Read the Fight choices without a change to the live battle.
use super::Action;
use crate::{Emulator, Move, Side, State};
use anyhow::{Result, bail, ensure};
use vibe_emu_core::debug::Register;

/// The first reason that the game rejects a move in the Fight menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MoveRestriction {
    NoPp = 1,
    Disabled,
    ChoiceItem,
    AssaultVest,
    Encore,
    GorillaTactics,
}

impl MoveRestriction {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::NoPp => "no PP left",
            Self::Disabled => "disabled",
            Self::ChoiceItem => "Choice item lock",
            Self::AssaultVest => "Assault Vest",
            Self::Encore => "Encore",
            Self::GorillaTactics => "Gorilla Tactics",
        }
    }
}

/// The result of the game checks for the next Fight action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FightMenu {
    /// Usable moves in slot order, Struggle, or the required action.
    pub actions: Vec<Action>,
    /// The game only checks individual slots if move selection is possible.
    pub blocked: Vec<(Move, MoveRestriction)>,
}

impl FightMenu {
    pub(crate) fn read(emu: &mut Emulator, state: &State, side: Side) -> Result<Self> {
        emu.set("hBattleTurn", side as u8)?;
        let mut actions = Vec::new();
        let mut blocked = Vec::new();
        if emu.call("CheckLockedIn")?.a != 0 {
            actions.push(Action::Continue);
        } else if ghost(emu, side)? {
            actions.push(Action::Fight);
        } else {
            for (slot, &movement) in state.active(side).moves.iter().enumerate() {
                if movement == Move::NO_MOVE {
                    continue;
                }
                if let Some(reason) = restriction(emu, slot as u8)? {
                    blocked.push((movement, reason));
                } else {
                    actions.push(Action::Move(movement));
                }
            }
            let struggle = emu.call("CheckUsableMoves")?.a != 0;
            ensure!(
                struggle == actions.is_empty(),
                "{side:?} move checks disagree about Struggle"
            );
            if struggle {
                actions.push(Action::Move(Move::STRUGGLE));
            }
        }
        Ok(Self { actions, blocked })
    }
}

pub(super) fn ghost(emu: &Emulator, side: Side) -> Result<bool> {
    Ok(side == Side::Player && emu.byte("wBattleType")? == crate::WildKind::Ghost as u8)
}

// CheckUsableMove takes the slot index in register A. The first slot is 0.
pub(super) fn restriction(emu: &mut Emulator, slot: u8) -> Result<Option<MoveRestriction>> {
    emu.register(Register::AF, u16::from(slot) << 8);
    Ok(Some(match emu.call("CheckUsableMove")?.a {
        0 => return Ok(None),
        1 => MoveRestriction::NoPp,
        2 => MoveRestriction::Disabled,
        3 => MoveRestriction::ChoiceItem,
        4 => MoveRestriction::AssaultVest,
        5 => MoveRestriction::Encore,
        6 => MoveRestriction::GorillaTactics,
        code => bail!("unknown move restriction {code} for slot {}", slot + 1),
    }))
}
