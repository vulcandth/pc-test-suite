use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(WING_ATTACK, Physical(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(WING_ATTACK, Physical(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(WING_ATTACK)
}
