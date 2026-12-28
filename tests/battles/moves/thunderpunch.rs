use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn paralyzes_on_roll_9() -> Result<()> {
    let b = effect_roll(THUNDERPUNCH, 9)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn no_paralysis_on_roll_10() -> Result<()> {
    let b = effect_roll(THUNDERPUNCH, 10)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
