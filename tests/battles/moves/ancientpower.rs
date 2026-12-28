use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn raises_all_five_stats_on_roll_9() -> Result<()> {
    let b = effect_roll(ANCIENTPOWER, 9)?;
    let stages = [Attack, Defense, Speed, SpAttack, SpDefense].map(|s| b.player().stage(s));
    assert_eq!(stages, [1; 5]);
    Ok(())
}

#[test]
fn no_stat_increase_on_roll_10() -> Result<()> {
    let b = effect_roll(ANCIENTPOWER, 10)?;
    let stages = [Attack, Defense, Speed, SpAttack, SpDefense].map(|s| b.player().stage(s));
    assert_eq!(stages, [0; 5]);
    Ok(())
}
