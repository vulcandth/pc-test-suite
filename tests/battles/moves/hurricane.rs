use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_29() -> Result<()> {
    let b = effect_roll(HURRICANE, 29)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_30() -> Result<()> {
    let b = effect_roll(HURRICANE, 30)?;
    assert!(!b.opponent().confused());
    Ok(())
}
