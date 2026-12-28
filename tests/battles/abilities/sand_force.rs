use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(weather: Move, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(DIGLETT, [SANDSTORM, SPLASH, attack]),
        mon(SNORLAX, [SPLASH]),
        attack,
    )
    .after(weather, SPLASH)
    .compare(Player, ability::SAND_FORCE, ability::ARENA_TRAP, expected)
}

#[test]
fn raises_ground_damage_in_sand() -> Result<()> {
    check(SANDSTORM, EARTHQUAKE, Greater)
}

#[test]
fn clear_weather_gives_no_boost() -> Result<()> {
    check(SPLASH, EARTHQUAKE, Equal)
}

#[test]
fn no_boost_for_normal_damage_in_sand() -> Result<()> {
    check(SANDSTORM, TACKLE, Equal)
}
