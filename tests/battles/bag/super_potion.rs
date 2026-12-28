use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_60_hp() -> Result<()> {
    bag::heal(item::SUPER_POTION, 60)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::SUPER_POTION)
}
