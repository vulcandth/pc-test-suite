use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_special_moves() -> Result<()> {
    item_power(item::WISE_GLASSES, WATER_GUN, Special(44))
}

#[test]
fn no_boost_for_physical_moves() -> Result<()> {
    item_power(item::WISE_GLASSES, TACKLE, Physical(40))
}
