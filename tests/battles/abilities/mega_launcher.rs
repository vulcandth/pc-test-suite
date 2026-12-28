use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(BLASTOISE, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::MEGA_LAUNCHER,
        ability::RAIN_DISH,
        expected,
    )
}

#[test]
fn raises_water_pulse_damage() -> Result<()> {
    check(WATER_PULSE, Greater)
}

#[test]
fn water_gun_gets_no_boost() -> Result<()> {
    check(WATER_GUN, Equal)
}
