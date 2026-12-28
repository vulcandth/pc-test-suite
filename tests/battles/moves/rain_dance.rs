use pc_test_suite::prelude::*;

#[test]
fn sets_rain() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}

#[test]
fn rain_lasts_five_turns_including_setup() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    for _ in 0..4 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn damp_rock_extends_rain() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [RAIN_DANCE]).item(item::DAMP_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn weather_stays_clear_without_rain_dance() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn rain_has_four_turns_left_without_damp_rock() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn rain_remains_on_the_fourth_turn() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}
