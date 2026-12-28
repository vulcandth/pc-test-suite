use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn raises_sp_defense_by_two() -> Result<()> {
    bag::stat(item::X_SP_DEF, SpDefense, 2)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_SP_DEF, Attack, 0)
}
