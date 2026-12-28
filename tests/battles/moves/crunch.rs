use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_defense_on_roll_19() -> Result<()> {
    let b = effect_roll(CRUNCH, 19)?;
    assert_eq!(b.opponent().stage(Defense), -1);
    Ok(())
}

#[test]
fn defense_stays_level_on_roll_20() -> Result<()> {
    let b = effect_roll(CRUNCH, 20)?;
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}
