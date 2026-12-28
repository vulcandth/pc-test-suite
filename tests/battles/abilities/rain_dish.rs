use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(SQUIRTLE, [RAIN_DANCE, SPLASH])
            .ability(ability::RAIN_DISH)
            .hp(40),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn restores_one_sixteenth() -> Result<()> {
    let mut b = battle()?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 16);
    Ok(())
}

#[test]
fn does_not_heal_in_clear_weather() -> Result<()> {
    let mut b = battle()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 40);
    Ok(())
}
