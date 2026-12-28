use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(NIGHT_SLASH, Physical(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(NIGHT_SLASH, Physical(70), 0)
}

#[test]
fn critical_hit_on_roll_two() -> Result<()> {
    check_critical(NIGHT_SLASH, 2, true)
}

#[test]
fn ordinary_hit_on_roll_three() -> Result<()> {
    check_critical(NIGHT_SLASH, 3, false)
}
