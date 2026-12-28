//! Observe the game decisions for priority and the final Speed comparison.
use super::Choices;
use crate::{Emulator, Side, artifacts::Trace};
use anyhow::{Result, ensure};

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

    pub(super) fn compare(emu: &mut Emulator, deadline: u64, trace: &mut Trace) -> Result<Self> {
        // CompareMovePriority leaves the two values in B and A.
        // The game inverts bit 7 before the comparison.
        let done = emu.caller()?;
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
        Ok(order)
    }

    pub(super) fn speed(
        emu: &mut Emulator,
        choices: &mut Choices,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<Option<u8>> {
        // SetFastestTurn also calls CheckSpeed for items, abilities, and effects.
        // Only the final comparison returns directly to DetermineMoveOrder.
        // The call can occur before or after the priority check.
        let Some(done) = emu.caller_in("DetermineMoveOrder", "DetermineMoveOrder.player_first")?
        else {
            emu.gb.step();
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
