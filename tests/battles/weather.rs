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

#[test]
fn weather_stays_clear_without_rain_dance() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn rain_has_four_turns_left_without_damp_rock() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn rain_remains_on_the_fourth_turn() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [RAIN_DANCE, SPLASH]), mon(EEVEE, [SPLASH]))?;
    b.turn(RAIN_DANCE, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().weather, Weather::Rain);
    Ok(())
}

#[test]
fn sun_lasts_five_turns_without_heat_rock() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [SUNNY_DAY]), mon(EEVEE, [SPLASH]))?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn heat_rock_extends_sun() -> Result<()> {
    let mut b = Battle::new(
        mon(CHARMANDER, [SUNNY_DAY]).item(item::HEAT_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn sandstorm_has_four_turns_left_without_smooth_rock() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(EEVEE, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn smooth_rock_extends_sandstorm() -> Result<()> {
    let mut b = Battle::new(
        mon(ONIX, [SANDSTORM]).item(item::SMOOTH_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn hail_has_four_turns_left_without_icy_rock() -> Result<()> {
    let mut b = Battle::new(mon(LAPRAS, [HAIL]), mon(EEVEE, [SPLASH]))?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.state().weather_turns, 4);
    Ok(())
}

#[test]
fn icy_rock_extends_hail() -> Result<()> {
    let mut b = Battle::new(
        mon(LAPRAS, [HAIL]).item(item::ICY_ROCK),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(HAIL, SPLASH)?;
    assert_eq!(b.state().weather_turns, 7);
    Ok(())
}

#[test]
fn ground_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(DIGLETT, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn steel_type_ignores_sandstorm() -> Result<()> {
    let mut b = Battle::new(mon(ONIX, [SANDSTORM]), mon(SKARMORY, [SPLASH]))?;
    b.turn(SANDSTORM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn swift_swim_does_not_change_speed_without_rain() -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        mon(JOLTEON, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn rain_dish_does_not_heal_in_clear_weather() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [RAIN_DANCE, SPLASH])
            .ability(ability::RAIN_DISH)
            .hp(40),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 40);
    Ok(())
}
