use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_9() -> Result<()> {
    let b = effect_roll(CONFUSION, 9)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_10() -> Result<()> {
    let b = effect_roll(CONFUSION, 10)?;
    assert!(!b.opponent().confused());
    Ok(())
}
