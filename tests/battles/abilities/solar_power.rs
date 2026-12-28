use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(CHARMANDER, [SUNNY_DAY]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn costs_an_eighth_of_max_hp_in_sun() -> Result<()> {
    let mut b = battle(ability::SOLAR_POWER)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}

#[test]
fn no_sun_damage_without_solar_power() -> Result<()> {
    let mut b = battle(ability::BLAZE)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
