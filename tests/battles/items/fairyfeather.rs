use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_fairy_power_by_twenty_percent() -> Result<()> {
    item_power(item::FAIRYFEATHER, DAZZLINGLEAM, Special(80 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, DAZZLINGLEAM, Special(80))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::FAIRYFEATHER, TACKLE, Physical(40))
}
