use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_120_hp() -> Result<()> {
    bag::heal(item::HYPER_POTION, 120)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::HYPER_POTION)
}
