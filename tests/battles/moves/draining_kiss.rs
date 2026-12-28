use crate::support::moves::drain;
use pc_test_suite::prelude::*;

#[test]
fn restores_three_quarters_of_damage() -> Result<()> {
    let b = drain(DRAINING_KISS, ability::CLEAR_BODY)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(b.player().hp - 90, loss * 3 / 4);
    Ok(())
}

#[test]
fn liquid_ooze_reverses_the_recovery() -> Result<()> {
    let b = drain(DRAINING_KISS, ability::LIQUID_OOZE)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(90 - b.player().hp, loss * 3 / 4);
    Ok(())
}
