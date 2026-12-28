use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(hp: u16, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(LEDIAN, [attack]).hp(hp), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        ability::SWARM,
        ability::EARLY_BIRD,
        expected,
    )
}

#[test]
fn raises_damage_at_one_third_hp() -> Result<()> {
    check(45, BUG_BITE, Greater)
}

#[test]
fn one_hp_above_the_limit_gives_no_boost() -> Result<()> {
    check(46, BUG_BITE, Equal)
}

#[test]
fn no_boost_for_a_different_move_type() -> Result<()> {
    check(45, TACKLE, Equal)
}
