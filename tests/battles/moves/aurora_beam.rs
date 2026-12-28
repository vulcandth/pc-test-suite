use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_attack_on_roll_9() -> Result<()> {
    let b = effect_roll(AURORA_BEAM, 9)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn attack_stays_level_on_roll_10() -> Result<()> {
    let b = effect_roll(AURORA_BEAM, 10)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
