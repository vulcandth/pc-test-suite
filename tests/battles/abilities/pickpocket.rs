use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SNEASEL, [SPLASH]).ability(ability),
        mon(EEVEE, [TACKLE]).item(item::LEFTOVERS),
    )
}

#[test]
fn steals_the_attackers_item_on_contact() -> Result<()> {
    let mut b = battle(ability::PICKPOCKET)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().item, item::LEFTOVERS);
    Ok(())
}

#[test]
fn no_theft_without_pickpocket() -> Result<()> {
    let mut b = battle(ability::KEEN_EYE)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
