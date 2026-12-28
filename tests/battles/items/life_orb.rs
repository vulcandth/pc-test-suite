use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_physical_power_by_thirty_percent() -> Result<()> {
    item_power(item::LIFE_ORB, TACKLE, Physical(52))
}

#[test]
fn boosts_special_power_by_thirty_percent() -> Result<()> {
    item_power(item::LIFE_ORB, WATER_GUN, Special(52))
}

fn attack(action: Move, response: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [action]).item(item::LIFE_ORB),
        mon(SNORLAX, [response]),
    )?;
    b.turn(action, response)?;
    Ok(b)
}

#[test]
fn one_hit_costs_a_tenth_of_max_hp() -> Result<()> {
    let b = attack(TACKLE, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 10);
    Ok(())
}

#[test]
fn no_hp_cost_for_a_status_move() -> Result<()> {
    let b = attack(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn no_hp_cost_against_protect() -> Result<()> {
    let b = attack(TACKLE, PROTECT)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
