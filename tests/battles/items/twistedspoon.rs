use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_psychic_power_by_twenty_percent() -> Result<()> {
    item_power(item::TWISTEDSPOON, PSYCHIC_M, Special(90 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, PSYCHIC_M, Special(90))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::TWISTEDSPOON, TACKLE, Physical(40))
}
