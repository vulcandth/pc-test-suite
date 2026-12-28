use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_accuracy_on_roll_29() -> Result<()> {
    let b = effect_roll(OCTAZOOKA, 29)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn accuracy_stays_level_on_roll_30() -> Result<()> {
    let b = effect_roll(OCTAZOOKA, 30)?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}
