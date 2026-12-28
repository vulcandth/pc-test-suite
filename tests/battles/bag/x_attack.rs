use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_by_two() -> Result<()> {
    bag::stat(item::X_ATTACK, Attack, 2)
}

#[test]
fn sp_attack_does_not_change() -> Result<()> {
    bag::stat(item::X_ATTACK, SpAttack, 0)
}
