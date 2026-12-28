use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(TYRANITAR, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn starts_sandstorm() -> Result<()> {
    let b = battle(ability::SAND_STREAM)?;
    assert_eq!(b.state().weather, Weather::Sandstorm);
    Ok(())
}

#[test]
fn no_sandstorm_without_sand_stream() -> Result<()> {
    let b = battle(ability::UNNERVE)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}
