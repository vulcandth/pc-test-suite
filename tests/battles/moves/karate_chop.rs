use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(KARATE_CHOP, Physical(50), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(KARATE_CHOP, Physical(50), 0)
}

#[test]
fn critical_hit_on_roll_two() -> Result<()> {
    check_critical(KARATE_CHOP, 2, true)
}

#[test]
fn ordinary_hit_on_roll_three() -> Result<()> {
    check_critical(KARATE_CHOP, 3, false)
}
