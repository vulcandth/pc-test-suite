use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(HYDRO_PUMP, Special(110), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(HYDRO_PUMP, Special(110), 0)
}

#[test]
fn hits_on_roll_79() -> Result<()> {
    check_accuracy(HYDRO_PUMP, 79, true)
}

#[test]
fn misses_on_roll_80() -> Result<()> {
    check_accuracy(HYDRO_PUMP, 80, false)
}
