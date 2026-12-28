use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(NINETALES, [SPLASH]).form(form::ALOLAN).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn starts_hail_on_entry() -> Result<()> {
    let b = battle(ability::SNOW_WARNING)?;
    assert_eq!(b.state().weather, Weather::Hail);
    Ok(())
}

#[test]
fn sky_stays_clear_without_snow_warning() -> Result<()> {
    let b = battle(ability::SNOW_CLOAK)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}
