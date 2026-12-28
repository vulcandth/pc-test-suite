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

#[test]
fn struggle_damages_the_target_at_zero_pp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]).pp(TACKLE, 0), mon(MAGIKARP, [SPLASH]))?;
    b.turn(STRUGGLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn struggle_costs_a_quarter_of_max_hp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]).pp(TACKLE, 0), mon(MAGIKARP, [SPLASH]))?;
    b.turn(STRUGGLE, SPLASH)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 4);
    Ok(())
}

#[test]
fn opponent_can_also_struggle() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [TACKLE]).pp(TACKLE, 0))?;
    b.turn(SPLASH, STRUGGLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn one_pp_allows_tackle_without_recoil() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]).pp(TACKLE, 1), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn dig_does_not_damage_during_the_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [SPLASH]))?;
    b.turn(DIG, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn tackle_misses_an_underground_target() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [TACKLE]))?;
    b.turn(DIG, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn earthquake_hits_an_underground_target() -> Result<()> {
    let mut b = Battle::new(mon(DIGLETT, [DIG]), mon(EEVEE, [EARTHQUAKE]))?;
    b.turn(DIG, EARTHQUAKE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn fly_takes_the_user_into_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [SPLASH]))?;
    b.turn(FLY, SPLASH)?;
    assert!(b.player().airborne());
    Ok(())
}

#[test]
fn fly_returns_the_user_to_the_ground() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [SPLASH]))?;
    b.turn(FLY, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().airborne());
    Ok(())
}

#[test]
fn tackle_misses_a_target_in_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [TACKLE]))?;
    b.turn(FLY, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn gust_hits_a_target_in_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [GUST]))?;
    b.turn(FLY, GUST)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}

#[test]
fn solar_beam_waits_without_a_power_herb() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [SOLAR_BEAM]), mon(SNORLAX, [SPLASH]))?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn solar_beam_consumes_the_power_herb() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [SOLAR_BEAM]).item(item::POWER_HERB),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn recharge_ends_after_one_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().recharging());
    Ok(())
}
