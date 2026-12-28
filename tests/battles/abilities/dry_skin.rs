use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(PARAS, [SUNNY_DAY]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn loses_an_eighth_of_max_hp_in_sun() -> Result<()> {
    let mut b = battle(ability::DRY_SKIN)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}

#[test]
fn no_sun_damage_without_dry_skin() -> Result<()> {
    let mut b = battle(ability::DAMP)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn heals_an_eighth_of_max_hp_in_rain() -> Result<()> {
    let mut b = Battle::new(
        mon(PARAS, [RAIN_DANCE]).ability(ability::DRY_SKIN).hp(20),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().hp, 20 + b.player().max_hp / 8);
    Ok(())
}

#[test]
fn no_rain_healing_without_dry_skin() -> Result<()> {
    let mut b = Battle::new(
        mon(PARAS, [RAIN_DANCE]).ability(ability::DAMP).hp(20),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().hp, 20);
    Ok(())
}
