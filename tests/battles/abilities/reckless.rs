use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(HITMONLEE, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::RECKLESS,
        ability::LIMBER,
        expected,
    )
}

#[test]
fn raises_damage_of_a_recoil_move() -> Result<()> {
    check(DOUBLE_EDGE, Greater)
}

#[test]
fn no_boost_for_a_move_without_recoil() -> Result<()> {
    check(TACKLE, Equal)
}
