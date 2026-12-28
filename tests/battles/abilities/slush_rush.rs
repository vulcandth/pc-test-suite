use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SLUSH_RUSH),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn doubles_speed_during_hail() -> Result<()> {
    let mut b = battle()?;
    b.turn(HAIL, SPLASH)?;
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
