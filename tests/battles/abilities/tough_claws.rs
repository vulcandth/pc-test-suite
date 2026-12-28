use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(AERODACTYL, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::TOUGH_CLAWS,
        ability::ROCK_HEAD,
        expected,
    )
}

#[test]
fn raises_contact_damage() -> Result<()> {
    check(TACKLE, Greater)
}

#[test]
fn no_boost_without_contact() -> Result<()> {
    check(WATER_GUN, Equal)
}
