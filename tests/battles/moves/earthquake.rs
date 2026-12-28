use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(response: Move, multiplier: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(SLOWPOKE, [EARTHQUAKE]).level(40),
        mon(EEVEE, [response]),
    )?;

    check_hit(&mut b, EARTHQUAKE, response, Physical(100), multiplier)
}

#[test]
fn double_damage_against_a_target_underground() -> Result<()> {
    hit(DIG, 2)
}

#[test]
fn normal_damage_against_a_target_on_the_ground() -> Result<()> {
    hit(SPLASH, 1)
}
