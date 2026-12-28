use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_speed_two_stages_on_roll_94() -> Result<()> {
    let b = status_roll(STRING_SHOT, 94)?;
    assert_eq!(b.opponent().stage(Speed), -2);
    Ok(())
}

#[test]
fn speed_stays_level_on_roll_95() -> Result<()> {
    let b = status_roll(STRING_SHOT, 95)?;
    assert_eq!(b.opponent().stage(Speed), 0);
    Ok(())
}
