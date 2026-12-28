//! Each requested choice or random value must have one use.
use super::Action;
use crate::{Emulator, Move};
use anyhow::{Context, Result, ensure};
use std::collections::VecDeque;

#[derive(Default, Debug)]
pub(crate) struct Choices {
    pub rolls: VecDeque<u8>,
    pub ranges: VecDeque<(u8, u8)>,
    pub menu_moves: VecDeque<Move>,
    pub ai_moves: VecDeque<u8>,
    pub ai_switches: VecDeque<u8>,
    pub learning: VecDeque<crate::learn::Choice>,
    pub refusals: VecDeque<crate::ItemUse>,
    pub retry_run: Option<Action>,
    pub critical_capture: VecDeque<u8>,
    pub shakes: VecDeque<u8>,
    pub replacements: [VecDeque<u8>; 2],
    pub contest: VecDeque<bool>,
    pub offers: VecDeque<Option<u8>>,
}

impl Choices {
    pub(crate) fn check_ranges(&self) -> Result<()> {
        for &(limit, value) in &self.ranges {
            ensure!(value < limit, "roll {value} is outside 0..{limit}");
        }
        Ok(())
    }

    pub(crate) fn handle_roll(
        &mut self,
        emu: &mut Emulator,
        limit: Option<u8>,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<()> {
        let selected = self
            .ranges
            .iter()
            .position(|&(bound, _)| Some(bound) == limit);
        let value = match selected {
            Some(index) => self.ranges.remove(index).map(|(_, value)| value),
            None => self.rolls.pop_front(),
        };
        if let Some(value) = value {
            trace
                .log
                .push_str(&format!("BattleRandom: {value}, limit {limit:?}\n"));
            emu.set("hRandomSub", value)?;
            emu.ret(value, if value == 0 { 0x80 } else { 0 })?;
        } else {
            emu.gb.step();
        }
        Ok(())
    }

    pub(crate) fn learn(
        &mut self,
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<()> {
        self.learning
            .pop_front()
            .context("all move slots are full. Use replace_move or decline_move")?
            .select(emu, deadline, trace)
    }

    pub(crate) fn check_used(&self) -> Result<()> {
        ensure!(self.contest.is_empty(), "unused contest choice");
        ensure!(self.offers.is_empty(), "the game did not offer a switch");
        ensure!(self.ai_moves.is_empty(), "unused AI move rolls");
        ensure!(self.ai_switches.is_empty(), "unused AI switch rolls");
        ensure!(
            self.learning.is_empty(),
            "unused level-up choices: {:?}",
            self.learning
        );
        ensure!(self.refusals.is_empty(), "unused Bag refusal");
        ensure!(self.retry_run.is_none(), "unused Run menu choice");
        ensure!(
            self.critical_capture.is_empty(),
            "unused critical capture rolls"
        );
        ensure!(
            self.shakes.is_empty(),
            "unused shake rolls: {}",
            self.shakes.len()
        );
        ensure!(
            self.rolls.is_empty(),
            "{} unused BattleRandom overrides",
            self.rolls.len()
        );
        ensure!(
            self.ranges.is_empty(),
            "unused BattleRandomRange values (limit, value): {:?}",
            self.ranges
        );
        ensure!(
            self.menu_moves.is_empty(),
            "unused move menu choices: {:?}",
            self.menu_moves
        );
        ensure!(
            self.replacements.iter().all(VecDeque::is_empty),
            "unused replacement choice"
        );
        Ok(())
    }
}
