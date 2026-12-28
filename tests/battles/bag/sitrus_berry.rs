use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_a_quarter_of_maximum_hp() -> Result<()> {
    bag::heal_fraction(item::SITRUS_BERRY, 4)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::SITRUS_BERRY)
}
