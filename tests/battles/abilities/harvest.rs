use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(EXEGGCUTE, [SUNNY_DAY])
            .ability(ability)
            .hp(100)
            .item(item::ORAN_BERRY),
        mon(SNORLAX, [DRAGON_RAGE]),
    )
}

#[test]
fn sun_restores_the_used_berry() -> Result<()> {
    let mut b = battle(ability::HARVEST)?;
    b.turn(SUNNY_DAY, DRAGON_RAGE)?;
    assert_eq!(b.player().item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn sun_cannot_restore_the_berry_without_harvest() -> Result<()> {
    let mut b = battle(ability::CHLOROPHYLL)?;
    b.turn(SUNNY_DAY, DRAGON_RAGE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
