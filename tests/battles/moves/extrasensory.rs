use crate::support::flinch_roll;
use pc_test_suite::prelude::*;

#[test]
fn flinch_prevents_the_action_on_roll_9() -> Result<()> {
    let b = flinch_roll(EXTRASENSORY, 9)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn target_can_act_on_roll_10() -> Result<()> {
    let b = flinch_roll(EXTRASENSORY, 10)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}
