use pc_test_suite::prelude::*;

fn glare(ability: Ability, weather: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability),
        mon(EEVEE, [SPLASH, GLARE]),
    )?;
    b.turn(weather, SPLASH)?;
    b.roll_in(100, 85).turn(SPLASH, GLARE)?;
    Ok(b)
}

#[test]
fn glare_misses_in_hail() -> Result<()> {
    let b = glare(ability::SNOW_CLOAK, HAIL)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn same_roll_hits_in_clear_weather() -> Result<()> {
    let b = glare(ability::SNOW_CLOAK, SPLASH)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}

#[test]
fn same_roll_hits_in_hail_without_the_ability() -> Result<()> {
    let b = glare(ability::SHARPNESS, HAIL)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
