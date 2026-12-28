use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn burns_on_roll_49() -> Result<()> {
    let b = effect_roll(SACRED_FIRE, 49)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn no_burn_on_roll_50() -> Result<()> {
    let b = effect_roll(SACRED_FIRE, 50)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
