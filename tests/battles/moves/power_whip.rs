use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(POWER_WHIP, Physical(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(POWER_WHIP, Physical(120), 0)
}

#[test]
fn hits_on_roll_84() -> Result<()> {
    check_accuracy(POWER_WHIP, 84, true)
}

#[test]
fn misses_on_roll_85() -> Result<()> {
    check_accuracy(POWER_WHIP, 85, false)
}
