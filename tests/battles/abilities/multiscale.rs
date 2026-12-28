use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(hp: u16, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(EEVEE, [TACKLE]),
        mon(DRAGONITE, [SPLASH]).hp(hp),
        TACKLE,
    )
    .compare(
        Opponent,
        ability::MULTISCALE,
        ability::INNER_FOCUS,
        expected,
    )
}

#[test]
fn reduces_damage_at_full_hp() -> Result<()> {
    check(166, Less)
}

#[test]
fn one_hp_below_full_gives_no_protection() -> Result<()> {
    check(165, Equal)
}
