use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(KLEAVOR, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::SHARPNESS,
        ability::SWARM,
        expected,
    )
}

#[test]
fn raises_slicing_damage() -> Result<()> {
    check(X_SCISSOR, Greater)
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    check(TACKLE, Equal)
}
