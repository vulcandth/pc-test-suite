use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn burns_on_roll_9() -> Result<()> {
    let b = effect_roll(EMBER, 9)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn no_burn_on_roll_10() -> Result<()> {
    let b = effect_roll(EMBER, 10)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
