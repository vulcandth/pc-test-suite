//! Read the final accuracy comparison from the running game.
use super::Choices;
use crate::{Emulator, Move, Side, artifacts::Trace};
use anyhow::{Context, Result, ensure};

/// A move that always hits can skip the accuracy check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccuracyCheck {
    pub user: Side,
    pub movement: Move,
    /// A roll below this value passes the accuracy check.
    pub limit: u8,
    /// The value from the game is in the range 0 to 99.
    pub roll: u8,
}

impl AccuracyCheck {
    pub(super) fn read(
        emu: &mut Emulator,
        choices: &mut Choices,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<Option<Self>> {
        if emu.gb.inspect().cpu().a != 100 {
            return Ok(None);
        }
        let Some(done) = emu.caller_in(
            "BattleCommand_checkhit.brightpowder_done",
            "BattleCommand_checkhit.Miss",
        )?
        else {
            return Ok(None);
        };
        // The move routine compares the result of BattleRandomRange with register B.
        let limit = emu.gb.inspect().cpu().b;
        let user = if emu.byte("hBattleTurn")? == 0 {
            Side::Player
        } else {
            Side::Opponent
        };
        let (_, prefix, _) = user.names();
        let movement = Move::from_id(emu.byte(&format!("{prefix}MoveStructAnimation"))?)
            .context("invalid move for the accuracy check")?;
        let random = emu.breakpoint("BattleRandom")?;
        let crash = emu.breakpoint("Crash")?;
        let mut selected = choices.accuracy[user as usize].pop_front();
        loop {
            let stop = emu.until(&[random, done, crash], deadline)?;
            ensure!(stop != crash, "game crash during the accuracy check");
            if stop == done {
                break;
            }
            if let Some(value) = selected.take() {
                Choices::apply_roll(emu, trace, Some(100), Some(value))?;
            } else {
                // The game can reject a byte and request another one.
                choices.handle_roll(emu, Some(100), trace)?;
            }
        }
        ensure!(selected.is_none(), "the game skipped an accuracy roll");
        let roll = emu.gb.inspect().cpu().a;
        trace.log.push_str(&format!(
            "Accuracy: {user:?} {movement:?}, limit {limit}, roll {roll}\n"
        ));
        Ok(Some(Self {
            user,
            movement,
            limit,
            roll,
        }))
    }
}
