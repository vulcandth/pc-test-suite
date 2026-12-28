use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DEWGONG, [RAIN_DANCE])
            .ability(ability)
            .status(Status::Burn),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn rain_cures_a_burn() -> Result<()> {
    let mut b = battle(ability::HYDRATION)?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn burn_remains_in_rain_without_hydration() -> Result<()> {
    let mut b = battle(ability::THICK_FAT)?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}
