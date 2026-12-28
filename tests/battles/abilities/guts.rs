use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(status: Status, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(MACHOP, [attack]).status(status),
        mon(SNORLAX, [SPLASH]),
        attack,
    )
    .compare(Player, ability::GUTS, ability::STEADFAST, expected)
}

#[test]
fn poison_raises_physical_damage() -> Result<()> {
    check(Status::Poison, TACKLE, Greater)
}

#[test]
fn healthy_user_gets_no_boost() -> Result<()> {
    check(Status::Healthy, TACKLE, Equal)
}

#[test]
fn poison_does_not_raise_special_damage() -> Result<()> {
    check(Status::Poison, WATER_GUN, Equal)
}
