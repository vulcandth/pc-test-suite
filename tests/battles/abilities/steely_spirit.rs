use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(PERRSERKER, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::STEELY_SPIRIT,
        ability::BATTLE_ARMOR,
        expected,
    )
}

#[test]
fn increases_steel_damage() -> Result<()> {
    check(BULLET_PUNCH, Greater)
}

#[test]
fn no_boost_for_normal_damage() -> Result<()> {
    check(TACKLE, Equal)
}
