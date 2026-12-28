use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(AQUA_TAIL, Physical(90), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(AQUA_TAIL, Physical(90), 0)
}

#[test]
fn hits_on_roll_89() -> Result<()> {
    check_accuracy(AQUA_TAIL, 89, true)
}

#[test]
fn misses_on_roll_90() -> Result<()> {
    check_accuracy(AQUA_TAIL, 90, false)
}
