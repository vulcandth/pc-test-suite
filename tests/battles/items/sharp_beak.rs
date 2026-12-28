use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_flying_power_by_twenty_percent() -> Result<()> {
    item_power(item::SHARP_BEAK, AERIAL_ACE, Physical(60 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, AERIAL_ACE, Physical(60))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::SHARP_BEAK, TACKLE, Physical(40))
}
