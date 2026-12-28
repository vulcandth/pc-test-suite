use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{self, Equal, Less};

fn boost(attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(EEVEE, [attack]), mon(SNORLAX, [DRAGON_RAGE]), attack)
        .response(DRAGON_RAGE)
        .first(Player)
        .compare(Opponent, item::ASSAULT_VEST, item::NO_ITEM, expected)
}

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [TACKLE, GROWL]).item(item::ASSAULT_VEST),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn reduces_special_damage() -> Result<()> {
    boost(WATER_GUN, Less)
}

#[test]
fn does_not_reduce_physical_damage() -> Result<()> {
    boost(TACKLE, Equal)
}

#[test]
fn prevents_a_status_move() -> Result<()> {
    let b = battle()?;
    let e = b.check_action(Player, GROWL).unwrap_err();
    assert!(e.to_string().contains("Assault Vest"));
    Ok(())
}

#[test]
fn allows_a_damaging_move() -> Result<()> {
    let b = battle()?;
    b.check_action(Player, TACKLE)?;
    Ok(())
}
