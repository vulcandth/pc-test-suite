use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn confuses_on_roll_64() -> Result<()> {
    let b = status_roll(SUPERSONIC, 64)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn no_confusion_on_roll_65() -> Result<()> {
    let b = status_roll(SUPERSONIC, 65)?;
    assert!(!b.opponent().confused());
    Ok(())
}
