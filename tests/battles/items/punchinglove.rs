use crate::support::{Damage, items::helmet};
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Greater};

fn boost(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
        attack,
    )
    .compare(Player, item::PUNCHINGLOVE, item::NO_ITEM, expected)
}

#[test]
fn boosts_a_punch() -> Result<()> {
    boost(FIRE_PUNCH, Greater)
}

#[test]
fn no_boost_for_tackle() -> Result<()> {
    boost(TACKLE, Equal)
}

#[test]
fn a_punch_avoids_rocky_helmet() -> Result<()> {
    let b = helmet(item::PUNCHINGLOVE, FIRE_PUNCH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn tackle_still_makes_contact() -> Result<()> {
    let b = helmet(item::PUNCHINGLOVE, TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
