use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(species: pc_test_suite::Species, power: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [LOW_KICK]).ability(ability::NO_GUARD),
        mon(species, [SPLASH]),
    )?;

    check_hit(&mut b, LOW_KICK, SPLASH, Physical(power), 1)
}

#[test]
fn power_twenty_below_ten_kg() -> Result<()> {
    hit(SQUIRTLE, 20)
}

#[test]
fn power_eighty_at_ninety_five_kg() -> Result<()> {
    hit(RAPIDASH, 80)
}
