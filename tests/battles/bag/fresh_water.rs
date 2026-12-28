use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_30_hp() -> Result<()> {
    bag::heal(item::FRESH_WATER, 30)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::FRESH_WATER)
}
