use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_physical_moves() -> Result<()> {
    item_power(item::MUSCLE_BAND, TACKLE, Physical(44))
}

#[test]
fn no_boost_for_special_moves() -> Result<()> {
    item_power(item::MUSCLE_BAND, WATER_GUN, Special(40))
}
