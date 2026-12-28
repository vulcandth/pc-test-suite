use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(MAREEP, [SPLASH]), attack).compare(
        Opponent,
        ability::FLUFFY,
        ability::MOTOR_DRIVE,
        expected,
    )
}

#[test]
fn reduces_contact_damage() -> Result<()> {
    check(TACKLE, Less)
}

#[test]
fn increases_fire_damage() -> Result<()> {
    check(EMBER, Greater)
}

#[test]
fn no_change_without_contact_or_fire() -> Result<()> {
    check(WATER_GUN, Equal)
}

#[test]
fn fire_and_contact_cancel_each_other() -> Result<()> {
    check(FIRE_PUNCH, Equal)
}
