use crate::support::Damage;
use pc_test_suite::{Species, prelude::*};
use std::cmp::Ordering::{self, Equal, Less};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(RAICHU, [attack]).level(41).ability(ability::NO_GUARD),
        mon(species, [SPLASH]),
        attack,
    )
    .compare(Opponent, item::EVIOLITE, item::NO_ITEM, expected)
}

#[test]
fn reduces_physical_damage_for_eevee() -> Result<()> {
    check(EEVEE, TACKLE, Less)
}

#[test]
fn no_physical_change_for_vaporeon() -> Result<()> {
    check(VAPOREON, TACKLE, Equal)
}

#[test]
fn reduces_special_damage_for_eevee() -> Result<()> {
    check(EEVEE, PSYBEAM, Less)
}

#[test]
fn no_special_change_for_vaporeon() -> Result<()> {
    check(VAPOREON, PSYBEAM, Equal)
}
