use pc_test_suite::prelude::*;

#[test]
fn opponent_solar_beam_charges_before_attacking() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(BULBASAUR, [SOLAR_BEAM]))?;
    b.turn(SPLASH, SOLAR_BEAM)?;
    assert!(b.opponent().charging());
    Ok(())
}

#[test]
fn opponent_finishes_charged_move() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]), mon(BULBASAUR, [SOLAR_BEAM]))?;
    b.turn(SPLASH, SOLAR_BEAM)?;
    let t = b.turn(SPLASH, Continue)?;
    assert!(t.after.player.hp < t.before.player.hp);
    Ok(())
}

#[test]
fn attacks_immediately_in_sun() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [SUNNY_DAY, SOLAR_BEAM]),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SUNNY_DAY, SPLASH)?;
    let t = b.turn(SOLAR_BEAM, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn power_herb_skips_charge() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [SOLAR_BEAM]).item(item::POWER_HERB),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn waits_without_a_power_herb() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SOLAR_BEAM]), mon(SNORLAX, [SPLASH]))?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn consumes_the_power_herb() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [SOLAR_BEAM]).item(item::POWER_HERB),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}
