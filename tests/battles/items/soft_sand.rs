use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_ground_power_by_twenty_percent() -> Result<()> {
    item_power(item::SOFT_SAND, EARTHQUAKE, Physical(100 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, EARTHQUAKE, Physical(100))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::SOFT_SAND, TACKLE, Physical(40))
}
