use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn check(target: Mon, first: Side, expected: Ordering) -> Result<()> {
    Damage::new(mon(PORYGON, [TACKLE]), target, TACKLE)
        .first(first)
        .compare(Player, ability::ANALYTIC, ability::TRACE, expected)
}

#[test]
fn raises_damage_when_the_user_acts_last() -> Result<()> {
    check(mon(EEVEE, [SPLASH]), Opponent, Greater)
}

#[test]
fn no_boost_when_the_user_acts_first() -> Result<()> {
    check(mon(SNORLAX, [SPLASH]), Player, Equal)
}
