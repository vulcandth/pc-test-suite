use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_74() -> Result<()> {
    let b = status_roll(SWEET_KISS, 74)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_75() -> Result<()> {
    let b = status_roll(SWEET_KISS, 75)?;
    assert!(!b.opponent().confused());
    Ok(())
}
