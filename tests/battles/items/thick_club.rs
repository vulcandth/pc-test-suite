use crate::support::Damage;
use pc_test_suite::{Species, prelude::*};
use std::cmp::Ordering::{self, Equal, Greater};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(species, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        item::THICK_CLUB,
        item::NO_ITEM,
        expected,
    )
}

#[test]
fn raises_physical_damage_for_cubone() -> Result<()> {
    check(CUBONE, TACKLE, Greater)
}

#[test]
fn no_physical_change_for_eevee() -> Result<()> {
    check(EEVEE, TACKLE, Equal)
}

#[test]
fn no_change_to_special_damage_for_cubone() -> Result<()> {
    check(CUBONE, WATER_GUN, Equal)
}

#[test]
fn also_raises_physical_damage_for_marowak() -> Result<()> {
    check(MAROWAK, TACKLE, Greater)
}
