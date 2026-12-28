use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(MEOWTH, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::TECHNICIAN,
        ability::UNNERVE,
        expected,
    )
}

#[test]
fn raises_damage_at_power_sixty() -> Result<()> {
    check(BITE, Greater)
}

#[test]
fn no_boost_above_power_sixty() -> Result<()> {
    check(X_SCISSOR, Equal)
}
