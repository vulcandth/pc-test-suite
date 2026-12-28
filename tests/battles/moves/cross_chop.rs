use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CROSS_CHOP, Physical(100), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CROSS_CHOP, Physical(100), 0)
}

#[test]
fn critical_hit_on_roll_two() -> Result<()> {
    check_critical(CROSS_CHOP, 2, true)
}

#[test]
fn ordinary_hit_on_roll_three() -> Result<()> {
    check_critical(CROSS_CHOP, 3, false)
}

#[test]
fn hits_on_roll_79() -> Result<()> {
    check_accuracy(CROSS_CHOP, 79, true)
}

#[test]
fn misses_on_roll_80() -> Result<()> {
    check_accuracy(CROSS_CHOP, 80, false)
}
