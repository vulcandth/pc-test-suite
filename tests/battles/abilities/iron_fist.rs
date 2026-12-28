use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(HITMONCHAN, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::IRON_FIST,
        ability::KEEN_EYE,
        expected,
    )
}

#[test]
fn raises_fire_punch_damage() -> Result<()> {
    check(FIRE_PUNCH, Greater)
}

#[test]
fn tackle_is_not_a_punch() -> Result<()> {
    check(TACKLE, Equal)
}
