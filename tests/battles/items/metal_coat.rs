use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_steel_power_by_twenty_percent() -> Result<()> {
    item_power(item::METAL_COAT, FLASH_CANNON, Special(80 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, FLASH_CANNON, Special(80))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::METAL_COAT, TACKLE, Physical(40))
}
