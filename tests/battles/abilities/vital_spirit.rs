use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(MANKEY, [SPLASH]).ability(ability), mon(PARAS, [SPORE]))
}

#[test]
fn prevents_sleep() -> Result<()> {
    let mut b = battle(ability::VITAL_SPIRIT)?;
    b.turn(SPLASH, SPORE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn spore_puts_mankey_to_sleep_without_vital_spirit() -> Result<()> {
    let mut b = battle(ability::ANGER_POINT)?;
    b.turn(SPLASH, SPORE)?;
    assert!(matches!(b.player().status, Status::Sleep(_)));
    Ok(())
}
