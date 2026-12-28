use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_19() -> Result<()> {
    let b = effect_roll(DIZZY_PUNCH, 19)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_20() -> Result<()> {
    let b = effect_roll(DIZZY_PUNCH, 20)?;
    assert!(!b.opponent().confused());
    Ok(())
}
