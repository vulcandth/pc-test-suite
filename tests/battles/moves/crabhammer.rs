use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CRABHAMMER, Physical(100), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CRABHAMMER, Physical(100), 0)
}

#[test]
fn critical_hit_on_roll_two() -> Result<()> {
    check_critical(CRABHAMMER, 2, true)
}

#[test]
fn ordinary_hit_on_roll_three() -> Result<()> {
    check_critical(CRABHAMMER, 3, false)
}

#[test]
fn hits_on_roll_94() -> Result<()> {
    check_accuracy(CRABHAMMER, 94, true)
}

#[test]
fn misses_on_roll_95() -> Result<()> {
    check_accuracy(CRABHAMMER, 95, false)
}
