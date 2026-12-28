use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_on_roll_9() -> Result<()> {
    let b = effect_roll(METAL_CLAW, 9)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn attack_stays_level_on_roll_10() -> Result<()> {
    let b = effect_roll(METAL_CLAW, 10)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
