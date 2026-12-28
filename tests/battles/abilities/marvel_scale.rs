use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(status: Status, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(EEVEE, [attack]),
        mon(DRAGONITE, [SPLASH]).status(status),
        attack,
    )
    .compare(
        Opponent,
        ability::MARVEL_SCALE,
        ability::INNER_FOCUS,
        expected,
    )
}

#[test]
fn poison_reduces_physical_damage() -> Result<()> {
    check(Status::Poison, TACKLE, Less)
}

#[test]
fn healthy_target_takes_normal_damage() -> Result<()> {
    check(Status::Healthy, TACKLE, Equal)
}

#[test]
fn poison_does_not_reduce_special_damage() -> Result<()> {
    check(Status::Poison, WATER_GUN, Equal)
}
