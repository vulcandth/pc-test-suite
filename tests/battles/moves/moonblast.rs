use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn lowers_special_attack_on_roll_9() -> Result<()> {
    let b = effect_roll(MOONBLAST, 9)?;
    assert_eq!(b.opponent().stage(SpAttack), -1);
    Ok(())
}

#[test]
fn special_attack_stays_level_on_roll_10() -> Result<()> {
    let b = effect_roll(MOONBLAST, 10)?;
    assert_eq!(b.opponent().stage(SpAttack), 0);
    Ok(())
}
