use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_special_defense_on_roll_19() -> Result<()> {
    let b = effect_roll(SHADOW_BALL, 19)?;
    assert_eq!(b.opponent().stage(SpDefense), -1);
    Ok(())
}

#[test]
fn special_defense_stays_level_on_roll_20() -> Result<()> {
    let b = effect_roll(SHADOW_BALL, 20)?;
    assert_eq!(b.opponent().stage(SpDefense), 0);
    Ok(())
}
