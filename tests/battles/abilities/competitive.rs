use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(JIGGLYPUFF, [SPLASH]).ability(ability),
        mon(EEVEE, [LEER]),
    )
}

#[test]
fn raises_special_attack_after_leer() -> Result<()> {
    let mut b = battle(ability::COMPETITIVE)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(SpAttack), 2);
    Ok(())
}

#[test]
fn no_boost_without_the_ability() -> Result<()> {
    let mut b = battle(ability::CUTE_CHARM)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}
