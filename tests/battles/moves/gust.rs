use crate::support::attacks::{Special, check_hit};
use pc_test_suite::prelude::*;

fn hit(response: Move, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(mon(SLOWPOKE, [GUST]), mon(EEVEE, [response]))?;

    check_hit(&mut b, GUST, response, Special(40), multiplier)
}

#[test]
fn double_damage_against_a_target_in_flight() -> Result<()> {
    hit(FLY, 2)
}

#[test]
fn normal_damage_against_a_target_on_the_ground() -> Result<()> {
    hit(SPLASH, 1)
}
