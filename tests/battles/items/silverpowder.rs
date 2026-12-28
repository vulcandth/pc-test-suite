use crate::support::{attacks::Physical, items::item_power};
use pc_test_suite::prelude::*;

#[test]
fn boosts_bug_power_by_twenty_percent() -> Result<()> {
    item_power(item::SILVERPOWDER, X_SCISSOR, Physical(80 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, X_SCISSOR, Physical(80))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::SILVERPOWDER, TACKLE, Physical(40))
}
