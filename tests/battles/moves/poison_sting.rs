use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn poisons_on_roll_29() -> Result<()> {
    let b = effect_roll(POISON_STING, 29)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn no_poison_on_roll_30() -> Result<()> {
    let b = effect_roll(POISON_STING, 30)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
