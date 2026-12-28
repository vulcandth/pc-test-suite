use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_dragon_power_by_twenty_percent() -> Result<()> {
    item_power(item::DRAGON_FANG, DRAGON_PULSE, Special(85 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, DRAGON_PULSE, Special(85))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::DRAGON_FANG, TACKLE, Physical(40))
}
