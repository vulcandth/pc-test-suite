use crate::support::flinch_roll;
use pc_test_suite::prelude::*;

#[test]
fn flinch_prevents_the_action_on_roll_19() -> Result<()> {
    let b = flinch_roll(ZEN_HEADBUTT, 19)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn target_can_act_on_roll_20() -> Result<()> {
    let b = flinch_roll(ZEN_HEADBUTT, 20)?;
    assert_eq!(b.opponent().stage(Attack), 2);
    Ok(())
}
