use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(SANDSHREW, [SANDSTORM, SPLASH]).ability(ability::SAND_RUSH),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn doubles_speed_during_sandstorm() -> Result<()> {
    let mut b = battle()?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, 2 * b.player().speed);
    Ok(())
}

#[test]
fn keeps_normal_speed_in_clear_weather() -> Result<()> {
    let mut b = battle()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}
