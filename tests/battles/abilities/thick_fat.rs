use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Opponent,
        ability::THICK_FAT,
        ability::IMMUNITY,
        expected,
    )
}

#[test]
fn reduces_fire_damage() -> Result<()> {
    check(EMBER, Less)
}

#[test]
fn reduces_ice_damage() -> Result<()> {
    check(ICE_BEAM, Less)
}

#[test]
fn water_damage_stays_the_same() -> Result<()> {
    check(WATER_GUN, Equal)
}
