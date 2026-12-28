use pc_test_suite::prelude::*;

#[test]
fn rain_dance_sets_rain() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}

#[test]
fn sunny_day_overwrites_rain() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SUNNY_DAY]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Sun);
    Ok(())
}

#[test]
fn rain_lasts_five_turns_including_setup() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    for _ in 0..4 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn damp_rock_extends_rain() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [RAIN_DANCE]).item(item::DAMP_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn sandstorm_hurts_unprotected_targets() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn rock_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn hail_hurts_unprotected_targets() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(
        b.opponent().max_hp - b.opponent().hp,
        b.opponent().max_hp / 16
    );
    Ok(())
}

#[test]
fn ice_type_ignores_hail() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn swift_swim_changes_speed_order() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        mon(JOLTEON, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn rain_dish_restores_one_sixteenth() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [RAIN_DANCE])
            .ability(ability::RAIN_DISH)
            .hp(40),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.player().hp, 40 + b.player().max_hp / 16);
    Ok(())
}
