use crate::support::flinch_roll;
use pc_test_suite::prelude::*;

#[test]
fn flinch_prevents_the_action_on_roll_29() -> Result<()> {
    let b = flinch_roll(ICICLE_CRASH, 29)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn target_can_act_on_roll_30() -> Result<()> {
    let b = flinch_roll(ICICLE_CRASH, 30)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}
