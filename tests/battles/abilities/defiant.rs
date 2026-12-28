use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(MANKEY, [SPLASH]).ability(ability), mon(EEVEE, [LEER]))
}

#[test]
fn raises_attack_after_leer() -> Result<()> {
    let mut b = battle(ability::DEFIANT)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn no_boost_without_the_ability() -> Result<()> {
    let mut b = battle(ability::VITAL_SPIRIT)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
