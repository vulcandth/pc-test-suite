use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(MARILL, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::HUGE_POWER,
        ability::THICK_FAT,
        expected,
    )
}

#[test]
fn raises_physical_damage() -> Result<()> {
    check(TACKLE, Greater)
}

#[test]
fn special_damage_stays_the_same() -> Result<()> {
    check(WATER_GUN, Equal)
}
