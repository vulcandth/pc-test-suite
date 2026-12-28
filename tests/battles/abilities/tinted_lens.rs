use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(BUTTERFREE, [attack]), mon(SQUIRTLE, [SPLASH]), attack).compare(
        Player,
        ability::TINTED_LENS,
        ability::COMPOUND_EYES,
        expected,
    )
}

#[test]
fn raises_damage_when_the_target_resists() -> Result<()> {
    check(EMBER, Greater)
}

#[test]
fn no_boost_for_neutral_damage() -> Result<()> {
    check(TACKLE, Equal)
}
