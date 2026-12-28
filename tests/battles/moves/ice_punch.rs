use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn freezes_on_roll_9() -> Result<()> {
    let b = effect_roll(ICE_PUNCH, 9)?;
    assert_eq!(b.opponent().status, Status::Freeze);
    Ok(())
}

#[test]
fn no_freeze_on_roll_10() -> Result<()> {
    let b = effect_roll(ICE_PUNCH, 10)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
