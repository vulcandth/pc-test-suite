use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(JYNX, [SPLASH]), attack).compare(
        Opponent,
        ability::FILTER,
        ability::OBLIVIOUS,
        expected,
    )
}

#[test]
fn reduces_super_effective_fire_damage() -> Result<()> {
    check(EMBER, Less)
}

#[test]
fn neutral_damage_stays_the_same() -> Result<()> {
    check(WATER_GUN, Equal)
}
