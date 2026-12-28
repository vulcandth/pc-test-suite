use crate::support::items::helmet;
use pc_test_suite::prelude::*;

#[test]
fn prevent_rocky_helmet_damage() -> Result<()> {
    let b = helmet(item::PROTECT_PADS, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn rocky_helmet_hurts_without_pads() -> Result<()> {
    let b = helmet(item::NO_ITEM, TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn prevent_iron_barbs_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).item(item::PROTECT_PADS),
        mon(SANDSLASH, [SPLASH])
            .form(form::ALOLAN)
            .ability(ability::IRON_BARBS),
    )?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
