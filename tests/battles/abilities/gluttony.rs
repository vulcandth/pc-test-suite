use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SNORLAX, [SPLASH])
            .ability(ability)
            .hp(100)
            .item(item::LIECHI_BERRY),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn eats_a_pinch_berry_above_quarter_hp() -> Result<()> {
    let mut b = battle(ability::GLUTTONY)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_without_gluttony() -> Result<()> {
    let mut b = battle(ability::IMMUNITY)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::LIECHI_BERRY);
    Ok(())
}
