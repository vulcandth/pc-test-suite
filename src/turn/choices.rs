//! Required choices must have one use. An optional value can expire after a turn.
use super::Action;
use crate::{Emulator, Move};
use anyhow::{Context, Result, ensure};
use std::collections::VecDeque;

#[derive(Default, Debug)]
pub(crate) struct Choices {
    pub accuracy: [VecDeque<u8>; 2],
    pub ties: VecDeque<u8>,
    pub rolls: VecDeque<u8>,
    pub optional_rolls: OptionalRolls,
    pub ranges: VecDeque<(u8, u8)>,
    pub menu_moves: VecDeque<Move>,
    pub ai_moves: VecDeque<u8>,
    pub ai_switches: VecDeque<u8>,
    pub cancel_evolutions: VecDeque<u8>,
    pub learning: VecDeque<crate::learn::Choice>,
    pub refusals: VecDeque<crate::ItemUse>,
    pub retry_run: Option<Action>,
    pub pickup: VecDeque<u8>,
    pub rare_pickup: VecDeque<u8>,
    pub critical_capture: VecDeque<u8>,
    pub shakes: VecDeque<u8>,
    pub replacements: [VecDeque<u8>; 2],
    pub contest: VecDeque<bool>,
    pub escape_rolls: VecDeque<u8>,
    pub after_faint: VecDeque<Option<u8>>,
    pub offers: VecDeque<Option<u8>>,
}

/// Keep optional values separate from required choices. Drop the unused values after one turn.
#[derive(Default, Debug)]
pub(crate) struct OptionalRolls {
    pub bytes: VecDeque<u8>,
    pub ranges: VecDeque<(u8, u8)>,
    pub used_bytes: Vec<u8>,
    pub used_ranges: Vec<(u8, u8)>,
}

impl OptionalRolls {
    pub fn apply(
        &mut self,
        choices: &mut Choices,
        emu: &mut Emulator,
        limit: Option<u8>,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<()> {
        let value = choices.required_roll(limit).or_else(|| {
            if let Some(bound) = limit {
                let value = take_range(&mut self.ranges, bound)?;
                self.used_ranges.push((bound, value));
                trace
                    .log
                    .push_str(&format!("Optional range: {bound}, roll {value}\n"));
                Some(value)
            } else {
                let value = self.bytes.pop_front()?;
                self.used_bytes.push(value);
                trace.log.push_str(&format!("Optional roll: {value}\n"));
                Some(value)
            }
        });
        Choices::apply_roll(emu, trace, limit, value)
    }
}

fn take_range(ranges: &mut VecDeque<(u8, u8)>, bound: u8) -> Option<u8> {
    let index = ranges.iter().position(|&(limit, _)| limit == bound)?;
    ranges.remove(index).map(|(_, value)| value)
}

impl Choices {
    fn required_roll(&mut self, limit: Option<u8>) -> Option<u8> {
        limit
            .and_then(|bound| take_range(&mut self.ranges, bound))
            .or_else(|| self.rolls.pop_front())
    }

    pub(crate) fn check_ranges(&self) -> Result<()> {
        for &value in &self.pickup {
            ensure!(value < 100, "Pickup roll {value} is outside 0..100");
        }
        for &value in self.accuracy.iter().flatten() {
            ensure!(value < 100, "accuracy roll {value} is outside 0..100");
        }
        for &(limit, value) in self.ranges.iter().chain(&self.optional_rolls.ranges) {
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
        let value = self.required_roll(limit);
        Self::apply_roll(emu, trace, limit, value)
    }

    pub(super) fn apply_roll(
        emu: &mut Emulator,
        trace: &mut crate::artifacts::Trace,
        limit: Option<u8>,
        value: Option<u8>,
    ) -> Result<()> {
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

    /// Return the random byte from the game or the test.
    /// The specified choice has priority over the next general roll.
    pub(super) fn observe_roll(
        &mut self,
        emu: &mut Emulator,
        trace: &mut crate::artifacts::Trace,
        deadline: u64,
        selected: Option<u8>,
    ) -> Result<u8> {
        let done = emu.caller()?;
        let value = selected.or_else(|| self.rolls.pop_front());
        Self::apply_roll(emu, trace, None, value)?;
        let crash = emu.breakpoint("Crash")?;
        ensure!(
            emu.until(&[done, crash], deadline)? == done,
            "game crash during the random check"
        );
        Ok(emu.gb.inspect().cpu().a)
    }

    // The range includes only the BattleRandom call for the escape check.
    // The game calculates the inclusive limit in register C.
    pub(super) fn escape_check(
        &mut self,
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<Option<super::EscapeCheck>> {
        if emu
            .caller_in("CheckRunSpeed.handleLoop", "CheckRunSpeed.cant_escape")?
            .is_none()
        {
            return Ok(None);
        }
        let attempt = emu.byte("wNumFleeAttempts")?;
        let limit = emu.gb.inspect().cpu().c;
        let value = self.escape_rolls.pop_front();
        let supplied = value.is_some() || !self.rolls.is_empty();
        let roll = self.observe_roll(emu, trace, deadline, value)?;
        trace.log.push_str(&format!(
            "Escape attempt {attempt}: limit {limit}, roll {roll}, override {}\n",
            supplied
        ));
        Ok(Some(super::EscapeCheck {
            attempt,
            limit,
            roll,
        }))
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
        ensure!(
            self.after_faint.is_empty(),
            "the game did not ask to use the next member"
        );
        ensure!(
            self.accuracy.iter().all(VecDeque::is_empty),
            "unused accuracy rolls: {:?}",
            self.accuracy
        );
        ensure!(
            self.pickup.is_empty(),
            "unused Pickup rolls: {:?}",
            self.pickup
        );
        ensure!(
            self.rare_pickup.is_empty(),
            "unused rare Pickup bytes: {:?}",
            self.rare_pickup
        );
        ensure!(self.ties.is_empty(), "unused Speed tie rolls");
        ensure!(self.escape_rolls.is_empty(), "unused escape rolls");
        ensure!(self.contest.is_empty(), "unused contest choice");
        ensure!(self.offers.is_empty(), "the game did not offer a switch");
        ensure!(self.ai_moves.is_empty(), "unused AI move rolls");
        ensure!(self.ai_switches.is_empty(), "unused AI switch rolls");
        ensure!(
            self.learning.is_empty(),
            "unused level-up choices: {:?}",
            self.learning
        );
        ensure!(
            self.cancel_evolutions.is_empty(),
            "unused evolution cancellation for player slots {:?}",
            self.cancel_evolutions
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

#[cfg(test)]
mod tests {
    use super::Choices;

    #[test]
    fn a_pickup_roll_excludes_100() {
        let mut choices = Choices::default();
        choices.pickup.push_back(99);
        choices.check_ranges().unwrap();
        choices.pickup.push_back(100);
        assert_eq!(
            choices.check_ranges().unwrap_err().to_string(),
            "Pickup roll 100 is outside 0..100"
        );
    }

    #[test]
    fn a_pickup_roll_cannot_supply_a_regular_range_check() {
        let mut choices = Choices::default();
        choices.pickup.push_back(1);
        assert_eq!(choices.required_roll(Some(100)), None);
        assert!(choices.check_used().is_err());
    }

    #[test]
    fn a_rare_pickup_byte_cannot_supply_an_ordinary_roll() {
        let mut choices = Choices::default();
        choices.rare_pickup.push_back(255);
        assert_eq!(choices.required_roll(None), None);
        assert!(choices.check_used().is_err());
    }

    #[test]
    fn an_optional_range_excludes_its_upper_limit() {
        let mut choices = Choices::default();
        choices.optional_rolls.ranges.push_back((10, 10));
        let err = choices.check_ranges().unwrap_err();
        assert_eq!(err.to_string(), "roll 10 is outside 0..10");
    }

    #[test]
    fn an_unused_optional_value_cannot_excuse_a_missing_required_check() {
        let mut choices = Choices::default();
        choices.optional_rolls.ranges.push_back((10, 9));
        choices.check_ranges().unwrap();
        choices.check_used().unwrap();
        choices.ranges.push_back((10, 9));
        assert!(choices.check_used().is_err());
    }
}
