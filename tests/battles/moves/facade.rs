use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(status: Status, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [FACADE])
            .ability(ability::NO_GUARD)
            .status(status),
        mon(EEVEE, [SPLASH]),
    )?;

    check_hit(&mut b, FACADE, SPLASH, Physical(70), multiplier)
}

#[test]
fn double_damage_for_a_poisoned_user() -> Result<()> {
    hit(Status::Poison, 2)
}

#[test]
fn double_damage_without_a_burn_penalty() -> Result<()> {
    hit(Status::Burn, 2)
}

#[test]
fn normal_damage_for_a_healthy_user() -> Result<()> {
    hit(Status::Healthy, 1)
}
