use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(TEDDIURSA, [DRAGON_RAGE]).ability(ability),
        mon(EEVEE, [SPLASH]).item(item::ORAN_BERRY).hp(100),
    )
}

#[test]
fn collects_the_berry_the_opponent_ate() -> Result<()> {
    let mut b = battle(ability::PICKUP)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.player().item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn no_berry_without_pickup() -> Result<()> {
    let mut b = battle(ability::QUICK_FEET)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
