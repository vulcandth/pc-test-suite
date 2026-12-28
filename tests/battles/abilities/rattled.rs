use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(MAGIKARP, [SPLASH]).ability(ability), mon(EEVEE, [BITE]))
}

#[test]
fn dark_damage_raises_speed() -> Result<()> {
    let mut b = battle(ability::RATTLED)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn speed_stays_level_without_rattled() -> Result<()> {
    let mut b = battle(ability::SWIFT_SWIM)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
