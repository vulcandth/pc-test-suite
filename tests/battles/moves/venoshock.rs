use crate::support::attacks::{Special, check_hit};
use pc_test_suite::prelude::*;

fn hit(status: Status, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [VENOSHOCK]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]).status(status),
    )?;

    check_hit(&mut b, VENOSHOCK, SPLASH, Special(65), multiplier)
}

#[test]
fn double_damage_against_poison() -> Result<()> {
    hit(Status::Poison, 2)
}

#[test]
fn double_damage_against_bad_poison() -> Result<()> {
    hit(Status::Toxic, 2)
}

#[test]
fn normal_damage_against_burn() -> Result<()> {
    hit(Status::Burn, 1)
}

#[test]
fn normal_damage_against_a_healthy_target() -> Result<()> {
    hit(Status::Healthy, 1)
}
