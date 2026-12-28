use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn boost(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(RAICHU, [attack]).level(35).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
        attack,
    )
    .compare(Player, item::EXPERT_BELT, item::NO_ITEM, expected)
}

#[test]
fn boosts_a_super_effective_hit() -> Result<()> {
    boost(MACH_PUNCH, Greater)
}

#[test]
fn does_not_boost_a_neutral_hit() -> Result<()> {
    boost(TACKLE, Equal)
}
