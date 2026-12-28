use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(EEVEE, [attack]),
        mon(PERSIAN, [SPLASH]).form(form::ALOLAN),
        attack,
    )
    .compare(Opponent, ability::FUR_COAT, ability::RATTLED, expected)
}

#[test]
fn reduces_physical_damage() -> Result<()> {
    check(TACKLE, Less)
}

#[test]
fn special_damage_stays_the_same() -> Result<()> {
    check(WATER_GUN, Equal)
}
