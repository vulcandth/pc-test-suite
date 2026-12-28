use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(SCIZOR, [SPLASH]), attack).compare(
        Opponent,
        ability::LIGHT_METAL,
        ability::SWARM,
        expected,
    )
}

#[test]
fn lower_weight_reduces_low_kick_damage() -> Result<()> {
    check(LOW_KICK, Less)
}

#[test]
fn weight_does_not_change_tackle_damage() -> Result<()> {
    check(TACKLE, Equal)
}
