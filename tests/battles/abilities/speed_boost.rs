use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(YANMA, [SPLASH]).ability(ability), mon(EEVEE, [SPLASH]))
}

#[test]
fn raises_speed_at_the_end_of_the_turn() -> Result<()> {
    let mut b = battle(ability::SPEED_BOOST)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn speed_stays_level_without_the_ability() -> Result<()> {
    let mut b = battle(ability::COMPOUND_EYES)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
