use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn raises_defense_by_two() -> Result<()> {
    bag::stat(item::X_DEFEND, Defense, 2)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_DEFEND, Attack, 0)
}
