use pc_test_suite::prelude::*;

fn glare(ability: Ability, weather: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SANDSHREW, [SANDSTORM, SPLASH])
            .form(form::PLAIN)
            .ability(ability),
        mon(EEVEE, [SPLASH, GLARE]),
    )?;
    b.turn(weather, SPLASH)?;
    b.roll_in(100, 85).turn(SPLASH, GLARE)?;
    Ok(b)
}

#[test]
fn glare_misses_in_sandstorm() -> Result<()> {
    let b = glare(ability::SAND_VEIL, SANDSTORM)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn same_roll_hits_in_clear_weather() -> Result<()> {
    let b = glare(ability::SAND_VEIL, SPLASH)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}

#[test]
fn same_roll_hits_in_sandstorm_without_the_ability() -> Result<()> {
    let b = glare(ability::SHARPNESS, SANDSTORM)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
