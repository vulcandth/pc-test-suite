use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_fighting_power_by_twenty_percent() -> Result<()> {
    item_power(item::BLACK_BELT, MACH_PUNCH, Physical(40 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, MACH_PUNCH, Physical(40))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::BLACK_BELT, TACKLE, Physical(40))
}
