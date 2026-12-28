use crate::support::Damage;
use pc_test_suite::{Species, prelude::*};
use std::cmp::Ordering::{self, Equal, Greater};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(species, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        item::LIGHT_BALL,
        item::NO_ITEM,
        expected,
    )
}

#[test]
fn raises_physical_damage_for_pikachu() -> Result<()> {
    check(PIKACHU, TACKLE, Greater)
}

#[test]
fn no_physical_change_for_eevee() -> Result<()> {
    check(EEVEE, TACKLE, Equal)
}

#[test]
fn raises_special_damage_for_pikachu() -> Result<()> {
    check(PIKACHU, WATER_GUN, Greater)
}

#[test]
fn no_special_change_for_eevee() -> Result<()> {
    check(EEVEE, WATER_GUN, Equal)
}
