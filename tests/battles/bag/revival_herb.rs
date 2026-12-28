use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_all_hp_of_a_fainted_member() -> Result<()> {
    bag::revive(item::REVIVAL_HERB, 1).map(drop)
}

#[test]
fn cannot_restore_hp_to_a_conscious_member() -> Result<()> {
    bag::conscious(item::REVIVAL_HERB)
}
