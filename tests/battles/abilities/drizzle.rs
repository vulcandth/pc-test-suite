use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(POLITOED, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn starts_rain() -> Result<()> {
    let b = battle(ability::DRIZZLE)?;
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}

#[test]
fn no_rain_without_drizzle() -> Result<()> {
    let b = battle(ability::DAMP)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}
