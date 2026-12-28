use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_defense_on_roll_29() -> Result<()> {
    let b = effect_roll(IRON_TAIL, 29)?;
    assert_eq!(b.opponent().stage(Defense), -1);
    Ok(())
}

#[test]
fn defense_stays_level_on_roll_30() -> Result<()> {
    let b = effect_roll(IRON_TAIL, 30)?;
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}
