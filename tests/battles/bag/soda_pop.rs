use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_50_hp() -> Result<()> {
    bag::heal(item::SODA_POP, 50)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::SODA_POP)
}
