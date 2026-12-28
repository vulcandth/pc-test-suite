use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GRIMER, [SPLASH]).ability(ability).item(item::LEFTOVERS),
        mon(EEVEE, [THIEF]),
    )
}

#[test]
fn prevents_theft_of_leftovers() -> Result<()> {
    let mut b = battle(ability::STICKY_HOLD)?;
    b.turn(SPLASH, THIEF)?;
    assert_eq!(b.player().item, item::LEFTOVERS);
    Ok(())
}

#[test]
fn thief_takes_leftovers_without_sticky_hold() -> Result<()> {
    let mut b = battle(ability::STENCH)?;
    b.turn(SPLASH, THIEF)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
