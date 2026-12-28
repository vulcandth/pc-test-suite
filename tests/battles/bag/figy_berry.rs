use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_a_third_of_maximum_hp() -> Result<()> {
    bag::heal_fraction(item::FIGY_BERRY, 3)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::FIGY_BERRY)
}
