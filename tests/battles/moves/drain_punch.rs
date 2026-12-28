use crate::support::moves::drain;
use pc_test_suite::prelude::*;

#[test]
fn restores_half_of_damage() -> Result<()> {
    let b = drain(DRAIN_PUNCH, ability::CLEAR_BODY)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(b.player().hp - 90, loss / 2);
    Ok(())
}

#[test]
fn liquid_ooze_reverses_the_recovery() -> Result<()> {
    let b = drain(DRAIN_PUNCH, ability::LIQUID_OOZE)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(90 - b.player().hp, loss / 2);
    Ok(())
}
