use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DRAGON_CLAW, Physical(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DRAGON_CLAW, Physical(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DRAGON_CLAW)
}
