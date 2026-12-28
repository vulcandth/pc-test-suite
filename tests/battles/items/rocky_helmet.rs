use crate::support::items::helmet;
use pc_test_suite::prelude::*;

#[test]
fn contact_costs_a_sixth_of_the_attackers_max_hp() -> Result<()> {
    let b = helmet(item::NO_ITEM, TACKLE)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 6);
    Ok(())
}

#[test]
fn no_damage_for_a_non_contact_hit() -> Result<()> {
    let b = helmet(item::NO_ITEM, WATER_GUN)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn the_first_hit_does_not_consume_the_helmet() -> Result<()> {
    let b = helmet(item::NO_ITEM, TACKLE)?;
    assert_eq!(b.opponent().item, item::ROCKY_HELMET);
    Ok(())
}
