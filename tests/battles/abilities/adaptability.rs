use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::ADAPTABILITY,
        ability::RUN_AWAY,
        expected,
    )
}

#[test]
fn raises_damage_when_the_move_matches_the_user_type() -> Result<()> {
    check(TACKLE, Greater)
}

#[test]
fn a_different_type_gets_no_boost() -> Result<()> {
    check(WATER_GUN, Equal)
}
