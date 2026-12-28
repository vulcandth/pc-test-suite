use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(hp: u16, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(CHARMANDER, [attack]).hp(hp),
        mon(SNORLAX, [SPLASH]),
        attack,
    )
    .compare(Player, ability::BLAZE, ability::SOLAR_POWER, expected)
}

#[test]
fn raises_damage_at_one_third_hp() -> Result<()> {
    check(38, EMBER, Greater)
}

#[test]
fn one_hp_above_the_limit_gives_no_boost() -> Result<()> {
    check(39, EMBER, Equal)
}

#[test]
fn no_boost_for_a_different_move_type() -> Result<()> {
    check(38, TACKLE, Equal)
}
