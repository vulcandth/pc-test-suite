use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(RHYDON, [SPLASH]), attack).compare(
        Opponent,
        ability::SOLID_ROCK,
        ability::ROCK_HEAD,
        expected,
    )
}

#[test]
fn reduces_super_effective_grass_damage() -> Result<()> {
    check(VINE_WHIP, Less)
}

#[test]
fn neutral_damage_stays_the_same() -> Result<()> {
    check(BITE, Equal)
}
