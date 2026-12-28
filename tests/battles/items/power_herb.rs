use pc_test_suite::prelude::*;

fn beam(setup: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(BULBASAUR, [SOLAR_BEAM, setup]).item(item::POWER_HERB),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(setup, SPLASH)?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}
#[test]
fn a_charge_consumes_the_herb() -> Result<()> {
    let b = beam(SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn solar_beam_keeps_the_herb_in_sun() -> Result<()> {
    let b = beam(SUNNY_DAY)?;
    assert_eq!(b.player().item, item::POWER_HERB);
    Ok(())
}

#[test]
fn dig_hits_on_the_same_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(DIGLETT, [DIG]).item(item::POWER_HERB),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(DIG, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn dig_waits_without_the_herb() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
