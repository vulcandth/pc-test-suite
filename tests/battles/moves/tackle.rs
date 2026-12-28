use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(TACKLE, Physical(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(TACKLE, Physical(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(TACKLE)
}

#[test]
fn ordinary_hit_on_critical_roll_two() -> Result<()> {
    check_critical(TACKLE, 2, false)
}

#[test]
fn critical_hit_on_roll_zero() -> Result<()> {
    check_critical(TACKLE, 0, true)
}
