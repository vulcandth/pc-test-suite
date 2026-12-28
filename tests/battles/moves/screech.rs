use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_defense_two_stages_on_roll_84() -> Result<()> {
    let b = status_roll(SCREECH, 84)?;
    assert_eq!(b.opponent().stage(Defense), -2);
    Ok(())
}

#[test]
fn defense_stays_level_on_roll_85() -> Result<()> {
    let b = status_roll(SCREECH, 85)?;
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}
