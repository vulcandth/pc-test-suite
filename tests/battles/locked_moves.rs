use pc_test_suite::prelude::*;

#[test]
fn dig_hides_underground_on_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    assert!(b.player().underground());
    Ok(())
}

#[test]
fn dig_strikes_on_second_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    let t = b.turn(Continue, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn dig_does_not_spend_pp_twice() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    let pp = b.player().pp(DIG);
    b.turn(Continue, SPLASH)?;
    assert_eq!(b.player().pp(DIG), pp);
    Ok(())
}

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
fn solar_beam_attacks_immediately_in_sun() -> Result<()> {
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
fn hyper_beam_requires_recharge() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    assert!(b.player().recharging());
    Ok(())
}

#[test]
fn recharge_turn_deals_no_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    let t = b.turn(Continue, SPLASH)?;
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}
