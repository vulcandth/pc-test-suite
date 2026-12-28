use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Greater, Less};

fn check(female: bool, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(NIDORINO, [WATER_GUN]),
        mon(SNORLAX, [SPLASH]).female(female),
        WATER_GUN,
    )
    .compare(Player, ability::RIVALRY, ability::POISON_POINT, expected)
}

#[test]
fn same_gender_raises_damage() -> Result<()> {
    check(false, Greater)
}

#[test]
fn opposite_gender_reduces_damage() -> Result<()> {
    check(true, Less)
}
