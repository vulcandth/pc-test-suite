use crate::support::capture::*;
use pc_test_suite::prelude::*;

// Use the game routine on a copy to check late turns without a long sequence of moves.
fn after(turns: u8, expected: u8) -> Result<()> {
    let b = wild().start()?;
    let mut emu = b.emulator().fork()?;
    emu.set("wCurItem", item::TIMER_BALL.id())?;
    emu.set("wTotalBattleTurns", turns + 1)?;
    assert_eq!(emu.call("GetModifiedCaptureRate")?.a, expected);
    Ok(())
}

#[test]
fn no_bonus_on_the_first_turn() -> Result<()> {
    rate(wild(), item::TIMER_BALL, 15)
}

#[test]
fn the_rate_reaches_the_cap_after_ten_turns() -> Result<()> {
    after(10, 60)
}

#[test]
fn the_rate_stays_at_the_cap_after_eleven_turns() -> Result<()> {
    after(11, 60)
}

#[test]
fn the_rate_stays_at_the_cap_after_81_turns() -> Result<()> {
    after(81, 60)
}

#[test]
#[ignore = "Timer Ball loses the maximum bonus after 82 turns on 8d20fd09. See docs/regressions.md."]
fn the_rate_stays_at_the_cap_after_82_turns() -> Result<()> {
    after(82, 60)
}

#[test]
fn one_turn_gives_a_thirty_percent_increase() -> Result<()> {
    let mut b = wild().bag([(item::TIMER_BALL, 1)]).start()?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(use_item(item::TIMER_BALL), SPLASH)?;
    assert_eq!(t.catch_rate, Some(19));
    Ok(())
}
