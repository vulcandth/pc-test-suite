use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(DROWZEE, [SPLASH]).ability(ability), mon(EEVEE, [SPORE]))
}

#[test]
fn prevents_sleep() -> Result<()> {
    let mut b = battle(ability::INSOMNIA)?;
    b.turn(SPLASH, SPORE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_causes_sleep_without_insomnia() -> Result<()> {
    let mut b = battle(ability::INNER_FOCUS)?;
    b.turn(SPLASH, SPORE)?;
    assert!(matches!(b.player().status, Status::Sleep(_)));
    Ok(())
}
