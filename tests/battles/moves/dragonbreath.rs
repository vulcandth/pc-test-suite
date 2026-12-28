use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn paralyzes_on_roll_29() -> Result<()> {
    let b = effect_roll(DRAGONBREATH, 29)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn no_paralysis_on_roll_30() -> Result<()> {
    let b = effect_roll(DRAGONBREATH, 30)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
