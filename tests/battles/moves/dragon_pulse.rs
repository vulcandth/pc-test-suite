use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DRAGON_PULSE, Special(85), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DRAGON_PULSE, Special(85), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DRAGON_PULSE)
}
