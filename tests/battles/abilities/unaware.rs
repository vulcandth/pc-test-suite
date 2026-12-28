use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(setup: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(EEVEE, [SPLASH, SWORDS_DANCE, TACKLE]),
        mon(CLEFABLE, [SPLASH]),
        TACKLE,
    )
    .after(setup, SPLASH)
    .compare(Opponent, ability::UNAWARE, ability::MAGIC_GUARD, expected)
}

#[test]
fn ignores_the_attack_boost_from_swords_dance() -> Result<()> {
    check(SWORDS_DANCE, Less)
}

#[test]
fn without_a_boost_damage_stays_the_same() -> Result<()> {
    check(SPLASH, Equal)
}
