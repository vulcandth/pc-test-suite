use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_100_hp() -> Result<()> {
    bag::heal(item::MOOMOO_MILK, 100)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::MOOMOO_MILK)
}
