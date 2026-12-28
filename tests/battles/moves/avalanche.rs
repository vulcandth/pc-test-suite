use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(response: Move, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [AVALANCHE]).ability(ability::NO_GUARD),
        mon(EEVEE, [response]),
    )?;

    check_hit(&mut b, AVALANCHE, response, Physical(60), multiplier)
}

#[test]
fn double_damage_after_damage() -> Result<()> {
    hit(DRAGON_RAGE, 2)
}

#[test]
fn normal_damage_without_damage() -> Result<()> {
    hit(SPLASH, 1)
}
