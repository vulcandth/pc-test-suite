use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_ice_power_by_twenty_percent() -> Result<()> {
    item_power(item::NEVERMELTICE, ICE_BEAM, Special(90 * 6 / 5))
}

#[test]
fn normal_power_without_the_item() -> Result<()> {
    item_power(item::NO_ITEM, ICE_BEAM, Special(90))
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    item_power(item::NEVERMELTICE, TACKLE, Physical(40))
}
