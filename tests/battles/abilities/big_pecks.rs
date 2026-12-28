use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(PIDGEY, [SPLASH]).ability(ability), mon(EEVEE, [LEER]))
}

#[test]
fn blocks_leer() -> Result<()> {
    let mut b = battle(ability::BIG_PECKS)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
fn leer_works_without_the_ability() -> Result<()> {
    let mut b = battle(ability::KEEN_EYE)?;
    b.turn(SPLASH, LEER)?;
    assert_eq!(b.player().stage(Defense), -1);
    Ok(())
}
