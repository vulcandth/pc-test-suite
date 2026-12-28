use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(EKANS, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]).hp(30).item(item::ORAN_BERRY),
    )
}

#[test]
fn prevents_berry_consumption() -> Result<()> {
    let mut b = battle(ability::UNNERVE)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn opponent_eats_a_berry_without_unnerve() -> Result<()> {
    let mut b = battle(ability::SHED_SKIN)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}
