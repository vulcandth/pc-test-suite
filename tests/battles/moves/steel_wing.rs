use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn raises_defense_on_roll_9() -> Result<()> {
    let b = effect_roll(STEEL_WING, 9)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}

#[test]
fn defense_stays_level_on_roll_10() -> Result<()> {
    let b = effect_roll(STEEL_WING, 10)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}
