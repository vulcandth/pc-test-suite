use pc_test_suite::prelude::*;

#[test]
fn overwrites_rain() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SUNNY_DAY]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Sun);
    Ok(())
}

#[test]
fn sun_lasts_five_turns_without_heat_rock() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [SUNNY_DAY]), mon(EEVEE, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn heat_rock_extends_sun() -> Result<()> {
    let mut b = Battle::new(
        mon(CHARMANDER, [SUNNY_DAY]).item(item::HEAT_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn rain_remains_without_sun() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}
