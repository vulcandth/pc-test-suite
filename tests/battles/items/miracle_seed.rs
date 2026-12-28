use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_grass_power_by_twenty_percent() -> Result<()> {
    item_power(item::MIRACLE_SEED, VINE_WHIP, Physical(45 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, VINE_WHIP, Physical(45))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::MIRACLE_SEED, TACKLE, Physical(40))
}
