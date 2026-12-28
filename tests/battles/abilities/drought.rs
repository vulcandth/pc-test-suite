use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(VULPIX, [SPLASH]).ability(ability), mon(EEVEE, [SPLASH]))
}

#[test]
fn starts_sun() -> Result<()> {
    let b = battle(ability::DROUGHT)?;
    assert_eq!(b.state().weather, Weather::Sun);
    Ok(())
}

#[test]
fn no_sun_without_drought() -> Result<()> {
    let b = battle(ability::FLASH_FIRE)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}
