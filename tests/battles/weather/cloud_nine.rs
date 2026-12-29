use super::*;
use ability::{CLOUD_NINE, DAMP};

fn speed(side: Side, user: Mon, setup: Move, ability: Ability, factor: u16) -> Result<()> {
    let team = [
        mon(EEVEE, [SPLASH]),
        mon(GOLDUCK, [SPLASH]).ability(ability),
    ];
    let mut b = battle(side, user, team)?;
    let t = play(&mut b, side, setup, SPLASH)?;
    let base = t.after.active(side).speed;
    assert_eq!(b.effective_speed(side)?, base * 2);
    let entry = play(&mut b, side, SPLASH, switch(2))?;
    assert_eq!(entry.after.weather, weather(setup));
    assert_eq!(entry.after.weather_turns, 3);
    assert_eq!(b.effective_speed(side)?, base * factor);
    let exit = play(&mut b, side, SPLASH, switch(1))?;
    assert_eq!(exit.after.weather_turns, 2);
    assert_eq!(b.effective_speed(side)?, base * 2);
    Ok(())
}

// The sign of the divisor gives the direction of the HP change.
fn hp(side: Side, user: Mon, setup: Move, ability: Ability, divisor: i32) -> Result<()> {
    let mut b = battle(side, user.hp(60), mon(GOLDUCK, [SPLASH]).ability(ability))?;
    let t = play(&mut b, side, setup, SPLASH)?;
    let subject = t.after.active(side);
    let change = i32::from(subject.max_hp).checked_div(divisor).unwrap_or(0);
    assert_eq!(t.after.weather, weather(setup));
    assert_eq!(i32::from(subject.hp), 60 + change);
    Ok(())
}

fn cure(side: Side, ability: Ability, expected: Status) -> Result<()> {
    let user = mon(DEWGONG, [RAIN_DANCE])
        .ability(ability::HYDRATION)
        .status(Status::Burn);
    let mut b = battle(side, user, mon(GOLDUCK, [SPLASH]).ability(ability))?;
    let t = play(&mut b, side, RAIN_DANCE, SPLASH)?;
    assert_eq!(t.after.weather, Weather::Rain);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn recovery(side: Side, setup: Move, ability: Ability, restored: u16) -> Result<()> {
    let user = mon(BULBASAUR, [SPLASH, HEALINGLIGHT]).hp(25);
    let mut b = battle(side, user, observer(GOLDUCK, setup).ability(ability))?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, HEALINGLIGHT, SPLASH)?;
    let before = t.before.active(side);
    assert_eq!(before.max_hp, 120);
    assert_eq!(t.after.weather, weather(setup));
    assert_eq!(t.before_residual.active(side).hp - before.hp, restored);
    Ok(())
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_cloud_nine_stops_chlorophyll_until_golduck_leaves() -> Result<()> {
    speed(
        Player,
        mon(BULBASAUR, [SUNNY_DAY, SPLASH]).ability(ability::CHLOROPHYLL),
        SUNNY_DAY,
        CLOUD_NINE,
        1,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_damp_keeps_chlorophyll_active() -> Result<()> {
    speed(
        Player,
        mon(BULBASAUR, [SUNNY_DAY, SPLASH]).ability(ability::CHLOROPHYLL),
        SUNNY_DAY,
        DAMP,
        2,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_cloud_nine_stops_swift_swim_until_golduck_leaves() -> Result<()> {
    speed(
        Player,
        mon(HORSEA, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        RAIN_DANCE,
        CLOUD_NINE,
        1,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_damp_keeps_swift_swim_active() -> Result<()> {
    speed(
        Player,
        mon(HORSEA, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        RAIN_DANCE,
        DAMP,
        2,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_cloud_nine_stops_sand_rush_until_golduck_leaves() -> Result<()> {
    speed(
        Player,
        mon(SANDSHREW, [SANDSTORM, SPLASH]).ability(ability::SAND_RUSH),
        SANDSTORM,
        CLOUD_NINE,
        1,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_damp_keeps_sand_rush_active() -> Result<()> {
    speed(
        Player,
        mon(SANDSHREW, [SANDSTORM, SPLASH]).ability(ability::SAND_RUSH),
        SANDSTORM,
        DAMP,
        2,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_cloud_nine_stops_slush_rush_until_golduck_leaves() -> Result<()> {
    speed(
        Player,
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SLUSH_RUSH),
        HAIL,
        CLOUD_NINE,
        1,
    )
}

#[test]
#[ignore = "A switch changes the other side's battle state. See docs/regressions.md."]
fn player_damp_keeps_slush_rush_active() -> Result<()> {
    speed(
        Player,
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SLUSH_RUSH),
        HAIL,
        DAMP,
        2,
    )
}

#[test]
fn player_cloud_nine_stops_sand_damage() -> Result<()> {
    hp(
        Player,
        mon(EEVEE, [SANDSTORM]).ability(ability::RUN_AWAY),
        SANDSTORM,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_sand_damage() -> Result<()> {
    hp(
        Player,
        mon(EEVEE, [SANDSTORM]).ability(ability::RUN_AWAY),
        SANDSTORM,
        DAMP,
        -16,
    )
}

#[test]
fn player_cloud_nine_stops_hail_damage() -> Result<()> {
    hp(
        Player,
        mon(EEVEE, [HAIL]).ability(ability::RUN_AWAY),
        HAIL,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_hail_damage() -> Result<()> {
    hp(
        Player,
        mon(EEVEE, [HAIL]).ability(ability::RUN_AWAY),
        HAIL,
        DAMP,
        -16,
    )
}

#[test]
fn player_cloud_nine_stops_dry_skin_in_sun() -> Result<()> {
    hp(
        Player,
        mon(PARAS, [SUNNY_DAY]).ability(ability::DRY_SKIN),
        SUNNY_DAY,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_dry_skin_in_sun() -> Result<()> {
    hp(
        Player,
        mon(PARAS, [SUNNY_DAY]).ability(ability::DRY_SKIN),
        SUNNY_DAY,
        DAMP,
        -8,
    )
}

#[test]
fn player_cloud_nine_stops_dry_skin_in_rain() -> Result<()> {
    hp(
        Player,
        mon(PARAS, [RAIN_DANCE]).ability(ability::DRY_SKIN),
        RAIN_DANCE,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_dry_skin_in_rain() -> Result<()> {
    hp(
        Player,
        mon(PARAS, [RAIN_DANCE]).ability(ability::DRY_SKIN),
        RAIN_DANCE,
        DAMP,
        8,
    )
}

#[test]
fn player_cloud_nine_stops_solar_power() -> Result<()> {
    hp(
        Player,
        mon(CHARMANDER, [SUNNY_DAY]).ability(ability::SOLAR_POWER),
        SUNNY_DAY,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_solar_power() -> Result<()> {
    hp(
        Player,
        mon(CHARMANDER, [SUNNY_DAY]).ability(ability::SOLAR_POWER),
        SUNNY_DAY,
        DAMP,
        -8,
    )
}

#[test]
fn player_cloud_nine_stops_rain_dish() -> Result<()> {
    hp(
        Player,
        mon(SQUIRTLE, [RAIN_DANCE]).ability(ability::RAIN_DISH),
        RAIN_DANCE,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_rain_dish() -> Result<()> {
    hp(
        Player,
        mon(SQUIRTLE, [RAIN_DANCE]).ability(ability::RAIN_DISH),
        RAIN_DANCE,
        DAMP,
        16,
    )
}

#[test]
fn player_cloud_nine_stops_ice_body() -> Result<()> {
    hp(
        Player,
        mon(DEWGONG, [HAIL]).ability(ability::ICE_BODY),
        HAIL,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn player_damp_allows_ice_body() -> Result<()> {
    hp(
        Player,
        mon(DEWGONG, [HAIL]).ability(ability::ICE_BODY),
        HAIL,
        DAMP,
        16,
    )
}

#[test]
fn player_cloud_nine_prevents_hydration() -> Result<()> {
    cure(Player, CLOUD_NINE, Status::Burn)
}

#[test]
fn player_damp_allows_hydration() -> Result<()> {
    cure(Player, DAMP, Status::Healthy)
}

#[test]
fn player_cloud_nine_makes_healinglight_restore_half_in_sun() -> Result<()> {
    recovery(Player, SUNNY_DAY, CLOUD_NINE, 60)
}

#[test]
fn player_healinglight_with_damp_in_sun() -> Result<()> {
    recovery(Player, SUNNY_DAY, DAMP, 80)
}

#[test]
fn player_cloud_nine_makes_healinglight_restore_half_in_rain() -> Result<()> {
    recovery(Player, RAIN_DANCE, CLOUD_NINE, 60)
}

#[test]
fn player_healinglight_with_damp_in_rain() -> Result<()> {
    recovery(Player, RAIN_DANCE, DAMP, 30)
}

#[test]
fn player_cloud_nine_makes_healinglight_restore_half_in_sand() -> Result<()> {
    recovery(Player, SANDSTORM, CLOUD_NINE, 60)
}

#[test]
fn player_healinglight_with_damp_in_sand() -> Result<()> {
    recovery(Player, SANDSTORM, DAMP, 30)
}

#[test]
fn player_cloud_nine_makes_healinglight_restore_half_in_hail() -> Result<()> {
    recovery(Player, HAIL, CLOUD_NINE, 60)
}

#[test]
fn player_healinglight_with_damp_in_hail() -> Result<()> {
    recovery(Player, HAIL, DAMP, 30)
}

#[test]
fn player_cloud_nine_makes_healinglight_restore_half_in_clear_weather() -> Result<()> {
    recovery(Player, SPLASH, CLOUD_NINE, 60)
}

#[test]
fn player_healinglight_with_damp_in_clear_weather() -> Result<()> {
    recovery(Player, SPLASH, DAMP, 60)
}

#[test]
fn opponent_cloud_nine_stops_chlorophyll_until_golduck_leaves() -> Result<()> {
    speed(
        Opponent,
        mon(BULBASAUR, [SUNNY_DAY, SPLASH]).ability(ability::CHLOROPHYLL),
        SUNNY_DAY,
        CLOUD_NINE,
        1,
    )
}

#[test]
fn opponent_damp_keeps_chlorophyll_active() -> Result<()> {
    speed(
        Opponent,
        mon(BULBASAUR, [SUNNY_DAY, SPLASH]).ability(ability::CHLOROPHYLL),
        SUNNY_DAY,
        DAMP,
        2,
    )
}

#[test]
fn opponent_cloud_nine_stops_swift_swim_until_golduck_leaves() -> Result<()> {
    speed(
        Opponent,
        mon(HORSEA, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        RAIN_DANCE,
        CLOUD_NINE,
        1,
    )
}

#[test]
fn opponent_damp_keeps_swift_swim_active() -> Result<()> {
    speed(
        Opponent,
        mon(HORSEA, [RAIN_DANCE, SPLASH]).ability(ability::SWIFT_SWIM),
        RAIN_DANCE,
        DAMP,
        2,
    )
}

#[test]
fn opponent_cloud_nine_stops_sand_rush_until_golduck_leaves() -> Result<()> {
    speed(
        Opponent,
        mon(SANDSHREW, [SANDSTORM, SPLASH]).ability(ability::SAND_RUSH),
        SANDSTORM,
        CLOUD_NINE,
        1,
    )
}

#[test]
fn opponent_damp_keeps_sand_rush_active() -> Result<()> {
    speed(
        Opponent,
        mon(SANDSHREW, [SANDSTORM, SPLASH]).ability(ability::SAND_RUSH),
        SANDSTORM,
        DAMP,
        2,
    )
}

#[test]
fn opponent_cloud_nine_stops_slush_rush_until_golduck_leaves() -> Result<()> {
    speed(
        Opponent,
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SLUSH_RUSH),
        HAIL,
        CLOUD_NINE,
        1,
    )
}

#[test]
fn opponent_damp_keeps_slush_rush_active() -> Result<()> {
    speed(
        Opponent,
        mon(SANDSHREW, [HAIL, SPLASH])
            .form(form::ALOLAN)
            .ability(ability::SLUSH_RUSH),
        HAIL,
        DAMP,
        2,
    )
}

#[test]
fn opponent_cloud_nine_stops_sand_damage() -> Result<()> {
    hp(
        Opponent,
        mon(EEVEE, [SANDSTORM]).ability(ability::RUN_AWAY),
        SANDSTORM,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_sand_damage() -> Result<()> {
    hp(
        Opponent,
        mon(EEVEE, [SANDSTORM]).ability(ability::RUN_AWAY),
        SANDSTORM,
        DAMP,
        -16,
    )
}

#[test]
fn opponent_cloud_nine_stops_hail_damage() -> Result<()> {
    hp(
        Opponent,
        mon(EEVEE, [HAIL]).ability(ability::RUN_AWAY),
        HAIL,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_hail_damage() -> Result<()> {
    hp(
        Opponent,
        mon(EEVEE, [HAIL]).ability(ability::RUN_AWAY),
        HAIL,
        DAMP,
        -16,
    )
}

#[test]
fn opponent_cloud_nine_stops_dry_skin_in_sun() -> Result<()> {
    hp(
        Opponent,
        mon(PARAS, [SUNNY_DAY]).ability(ability::DRY_SKIN),
        SUNNY_DAY,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_dry_skin_in_sun() -> Result<()> {
    hp(
        Opponent,
        mon(PARAS, [SUNNY_DAY]).ability(ability::DRY_SKIN),
        SUNNY_DAY,
        DAMP,
        -8,
    )
}

#[test]
fn opponent_cloud_nine_stops_dry_skin_in_rain() -> Result<()> {
    hp(
        Opponent,
        mon(PARAS, [RAIN_DANCE]).ability(ability::DRY_SKIN),
        RAIN_DANCE,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_dry_skin_in_rain() -> Result<()> {
    hp(
        Opponent,
        mon(PARAS, [RAIN_DANCE]).ability(ability::DRY_SKIN),
        RAIN_DANCE,
        DAMP,
        8,
    )
}

#[test]
fn opponent_cloud_nine_stops_solar_power() -> Result<()> {
    hp(
        Opponent,
        mon(CHARMANDER, [SUNNY_DAY]).ability(ability::SOLAR_POWER),
        SUNNY_DAY,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_solar_power() -> Result<()> {
    hp(
        Opponent,
        mon(CHARMANDER, [SUNNY_DAY]).ability(ability::SOLAR_POWER),
        SUNNY_DAY,
        DAMP,
        -8,
    )
}

#[test]
fn opponent_cloud_nine_stops_rain_dish() -> Result<()> {
    hp(
        Opponent,
        mon(SQUIRTLE, [RAIN_DANCE]).ability(ability::RAIN_DISH),
        RAIN_DANCE,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_rain_dish() -> Result<()> {
    hp(
        Opponent,
        mon(SQUIRTLE, [RAIN_DANCE]).ability(ability::RAIN_DISH),
        RAIN_DANCE,
        DAMP,
        16,
    )
}

#[test]
fn opponent_cloud_nine_stops_ice_body() -> Result<()> {
    hp(
        Opponent,
        mon(DEWGONG, [HAIL]).ability(ability::ICE_BODY),
        HAIL,
        CLOUD_NINE,
        0,
    )
}

#[test]
fn opponent_damp_allows_ice_body() -> Result<()> {
    hp(
        Opponent,
        mon(DEWGONG, [HAIL]).ability(ability::ICE_BODY),
        HAIL,
        DAMP,
        16,
    )
}

#[test]
fn opponent_cloud_nine_prevents_hydration() -> Result<()> {
    cure(Opponent, CLOUD_NINE, Status::Burn)
}

#[test]
fn opponent_damp_allows_hydration() -> Result<()> {
    cure(Opponent, DAMP, Status::Healthy)
}

#[test]
fn opponent_cloud_nine_makes_healinglight_restore_half_in_sun() -> Result<()> {
    recovery(Opponent, SUNNY_DAY, CLOUD_NINE, 60)
}

#[test]
fn opponent_healinglight_with_damp_in_sun() -> Result<()> {
    recovery(Opponent, SUNNY_DAY, DAMP, 80)
}

#[test]
fn opponent_cloud_nine_makes_healinglight_restore_half_in_rain() -> Result<()> {
    recovery(Opponent, RAIN_DANCE, CLOUD_NINE, 60)
}

#[test]
fn opponent_healinglight_with_damp_in_rain() -> Result<()> {
    recovery(Opponent, RAIN_DANCE, DAMP, 30)
}

#[test]
fn opponent_cloud_nine_makes_healinglight_restore_half_in_sand() -> Result<()> {
    recovery(Opponent, SANDSTORM, CLOUD_NINE, 60)
}

#[test]
fn opponent_healinglight_with_damp_in_sand() -> Result<()> {
    recovery(Opponent, SANDSTORM, DAMP, 30)
}

#[test]
fn opponent_cloud_nine_makes_healinglight_restore_half_in_hail() -> Result<()> {
    recovery(Opponent, HAIL, CLOUD_NINE, 60)
}

#[test]
fn opponent_healinglight_with_damp_in_hail() -> Result<()> {
    recovery(Opponent, HAIL, DAMP, 30)
}

#[test]
fn opponent_cloud_nine_makes_healinglight_restore_half_in_clear_weather() -> Result<()> {
    recovery(Opponent, SPLASH, CLOUD_NINE, 60)
}

#[test]
fn opponent_healinglight_with_damp_in_clear_weather() -> Result<()> {
    recovery(Opponent, SPLASH, DAMP, 60)
}
