use crate::support::moves::against_evasion;
use pc_test_suite::prelude::*;

#[test]
fn hits_at_high_evasion_with_the_worst_accuracy_roll() -> Result<()> {
    let b = against_evasion(FEINT_ATTACK)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_misses_under_the_same_conditions() -> Result<()> {
    let b = against_evasion(TACKLE)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
