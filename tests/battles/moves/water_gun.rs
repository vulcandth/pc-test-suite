use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(WATER_GUN, Special(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(WATER_GUN, Special(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(WATER_GUN)
}
