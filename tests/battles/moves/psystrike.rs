use crate::support::attacks::{SpecialAgainstDefense, check_hit};
use pc_test_suite::prelude::*;

fn hit(evs: [u8; 6], power: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [PSYSTRIKE])
            .ability(ability::NO_GUARD)
            .dvs([15, 0, 15, 15, 15, 15]),
        mon(EEVEE, [SPLASH]).evs(evs),
    )?;

    check_hit(&mut b, PSYSTRIKE, SPLASH, SpecialAgainstDefense(power), 1)
}

#[test]
fn uses_special_attack_against_defense() -> Result<()> {
    hit([0, 0, 252, 0, 0, 0], 100)
}

#[test]
fn extra_special_defense_does_not_reduce_damage() -> Result<()> {
    hit([0, 0, 0, 0, 0, 252], 100)
}
