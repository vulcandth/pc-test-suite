use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_normal_power_by_twenty_percent() -> Result<()> {
    item_power(item::SILK_SCARF, TACKLE, Physical(40 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, TACKLE, Physical(40))
}

#[test]
fn no_boost_for_water_gun() -> Result<()> {
    item_power(item::SILK_SCARF, WATER_GUN, Special(40))
}
