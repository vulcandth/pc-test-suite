use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn raises_sp_attack_by_two() -> Result<()> {
    bag::stat(item::X_SP_ATK, SpAttack, 2)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_SP_ATK, Attack, 0)
}
