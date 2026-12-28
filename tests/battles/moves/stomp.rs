use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(setup: Move, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [STOMP, SPLASH]).ability(ability::NO_GUARD),
        mon(EEVEE, [setup, GROWL]),
    )?;
    b.turn(SPLASH, setup)?;
    check_hit(&mut b, STOMP, GROWL, Physical(65), multiplier)
}

#[test]
fn double_damage_after_minimize() -> Result<()> {
    hit(MINIMIZE, 2)
}

#[test]
fn normal_damage_without_minimize() -> Result<()> {
    hit(SPLASH, 1)
}
