use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_special_defense_on_roll_9() -> Result<()> {
    let b = effect_roll(FLASH_CANNON, 9)?;
    assert_eq!(b.opponent().stage(SpDefense), -1);
    Ok(())
}

#[test]
fn special_defense_stays_level_on_roll_10() -> Result<()> {
    let b = effect_roll(FLASH_CANNON, 10)?;
    assert_eq!(b.opponent().stage(SpDefense), 0);
    Ok(())
}
