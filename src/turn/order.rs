//! Observe the game decisions for priority and the final Speed comparison.
use super::Choices;
use crate::{Emulator, Side, artifacts::Trace};
use anyhow::{Result, ensure};
use vibe_emu_core::gameboy::Breakpoint;

/// The game can end a turn before it compares the selected actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveOrder {
    pub player_priority: i8,
    pub opponent_priority: i8,
    /// The byte from the Speed comparison. A higher priority can override the result.
    pub tie_roll: Option<u8>,
}

impl MoveOrder {
    /// Get the priority after the game applies the ability.
    pub fn priority(&self, side: Side) -> i8 {
        match side {
            Side::Player => self.player_priority,
            Side::Opponent => self.opponent_priority,
        }
    }

    // CheckMoveSpeed can compare priority to order item messages.
    // SetFastestTurn can also compare Speed for items and abilities.
    // Only the final comparisons return directly to DetermineMoveOrder.
    fn decision_return(emu: &mut Emulator) -> Result<Option<Breakpoint>> {
        let done = emu.caller_in("DetermineMoveOrder", "DetermineMoveOrder.player_first")?;
        if done.is_none() {
            emu.gb.step();
        }
        Ok(done)
    }

    pub(super) fn compare(
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<Option<Self>> {
        let Some(done) = Self::decision_return(emu)? else {
            return Ok(None);
        };
        // CompareMovePriority leaves the two values in B and A.
        // The game inverts bit 7 before the comparison.
        let crash = emu.breakpoint("Crash")?;
        ensure!(
            emu.until(&[done, crash], deadline)? == done,
            "game crash during the priority comparison"
        );
        let cpu = emu.gb.inspect().cpu();
        let order = Self {
            player_priority: (cpu.b ^ 0x80) as i8,
            opponent_priority: (cpu.a ^ 0x80) as i8,
            tie_roll: None,
        };
        trace.log.push_str(&format!(
            "Priority: player {}, opponent {}\n",
            order.player_priority, order.opponent_priority
        ));
        Ok(Some(order))
    }

    pub(super) fn speed(
        emu: &mut Emulator,
        choices: &mut Choices,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<Option<u8>> {
        let Some(done) = Self::decision_return(emu)? else {
            return Ok(None);
        };
        let random = emu.breakpoint("BattleRandom")?;
        let crash = emu.breakpoint("Crash")?;
        let stop = emu.until(&[done, random, crash], deadline)?;
        ensure!(stop != crash, "game crash during the Speed comparison");
        if stop == random {
            let selected = choices.ties.pop_front();
            let roll = choices.observe_roll(emu, trace, deadline, selected)?;
            trace.log.push_str(&format!("Speed tie: roll {roll}\n"));
            return Ok(Some(roll));
        }
        Ok(None)
    }
}
