use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_rock_power_by_twenty_percent() -> Result<()> {
    item_power(item::HARD_STONE, ROCK_SLIDE, Physical(75 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, ROCK_SLIDE, Physical(75))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::HARD_STONE, TACKLE, Physical(40))
}
