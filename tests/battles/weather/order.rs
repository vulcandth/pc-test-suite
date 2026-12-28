use super::*;

fn entry(side: Side, fast: Move, slow: Move, rock: Item) -> Result<()> {
    let b = battle(
        side,
        setter(fast).level(80).item(rock),
        setter(slow).level(20),
    )?;
    let state = b.state();
    assert!(state.active(side).speed > state.active(side.other()).speed);
    assert_eq!(state.weather, weather(slow));
    assert_eq!(state.weather_turns, 5);
    Ok(())
}

fn actions(side: Side, fast: Move, slow: Move, room: bool) -> Result<()> {
    let user = mon(MEW, [TRICK_ROOM, SPLASH, fast]);
    let mut b = battle(side, user, mon(SNORLAX, [slow, SPLASH]))?;
    play(&mut b, side, if room { TRICK_ROOM } else { SPLASH }, SPLASH)?;
    let t = play(&mut b, side, fast, slow)?;
    assert_eq!(t.first, if room { side.other() } else { side });
    assert_eq!(t.after.weather, weather(if room { fast } else { slow }));
    assert_eq!(t.after.weather_turns, 4);
    Ok(())
}

fn gas(side: Side, movement: Move, ability: Ability, expected: Weather) -> Result<()> {
    let team = [
        mon(KOFFING, [SPLASH]).ability(ability),
        mon(EEVEE, [SPLASH]),
    ];
    let mut b = battle(side, team, setter(movement))?;
    assert_eq!(b.state().weather, expected);
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.after.weather, weather(movement));
    assert_eq!(t.after.weather_turns, 4);
    Ok(())
}

#[test]
fn player_faster_drought_yields_to_drizzle() -> Result<()> {
    entry(Player, SUNNY_DAY, RAIN_DANCE, item::HEAT_ROCK)
}

#[test]
fn player_faster_drought_yields_to_sand_stream() -> Result<()> {
    entry(Player, SUNNY_DAY, SANDSTORM, item::HEAT_ROCK)
}

#[test]
fn player_faster_drought_yields_to_snow_warning() -> Result<()> {
    entry(Player, SUNNY_DAY, HAIL, item::HEAT_ROCK)
}

#[test]
fn player_rain_dance_overwrites_faster_sunny_day() -> Result<()> {
    actions(Player, SUNNY_DAY, RAIN_DANCE, false)
}

#[test]
fn player_sunny_day_overwrites_rain_dance_in_trick_room() -> Result<()> {
    actions(Player, SUNNY_DAY, RAIN_DANCE, true)
}

#[test]
fn player_neutralizing_gas_delays_drought_until_koffing_leaves() -> Result<()> {
    gas(Player, SUNNY_DAY, ability::NEUTRALIZING_GAS, Weather::Clear)
}

#[test]
fn player_stench_does_not_delay_drought() -> Result<()> {
    gas(Player, SUNNY_DAY, ability::STENCH, Weather::Sun)
}

#[test]
fn player_faster_drizzle_yields_to_drought() -> Result<()> {
    entry(Player, RAIN_DANCE, SUNNY_DAY, item::DAMP_ROCK)
}

#[test]
fn player_faster_drizzle_yields_to_sand_stream() -> Result<()> {
    entry(Player, RAIN_DANCE, SANDSTORM, item::DAMP_ROCK)
}

#[test]
fn player_faster_drizzle_yields_to_snow_warning() -> Result<()> {
    entry(Player, RAIN_DANCE, HAIL, item::DAMP_ROCK)
}

#[test]
fn player_sandstorm_overwrites_faster_rain_dance() -> Result<()> {
    actions(Player, RAIN_DANCE, SANDSTORM, false)
}

#[test]
fn player_rain_dance_overwrites_sandstorm_in_trick_room() -> Result<()> {
    actions(Player, RAIN_DANCE, SANDSTORM, true)
}

#[test]
fn player_neutralizing_gas_delays_drizzle_until_koffing_leaves() -> Result<()> {
    gas(
        Player,
        RAIN_DANCE,
        ability::NEUTRALIZING_GAS,
        Weather::Clear,
    )
}

#[test]
fn player_stench_does_not_delay_drizzle() -> Result<()> {
    gas(Player, RAIN_DANCE, ability::STENCH, Weather::Rain)
}

#[test]
fn player_faster_sand_stream_yields_to_drought() -> Result<()> {
    entry(Player, SANDSTORM, SUNNY_DAY, item::SMOOTH_ROCK)
}

#[test]
fn player_faster_sand_stream_yields_to_drizzle() -> Result<()> {
    entry(Player, SANDSTORM, RAIN_DANCE, item::SMOOTH_ROCK)
}

#[test]
fn player_faster_sand_stream_yields_to_snow_warning() -> Result<()> {
    entry(Player, SANDSTORM, HAIL, item::SMOOTH_ROCK)
}

#[test]
fn player_hail_overwrites_faster_sandstorm() -> Result<()> {
    actions(Player, SANDSTORM, HAIL, false)
}

#[test]
fn player_sandstorm_overwrites_hail_in_trick_room() -> Result<()> {
    actions(Player, SANDSTORM, HAIL, true)
}

#[test]
fn player_neutralizing_gas_delays_sand_stream_until_koffing_leaves() -> Result<()> {
    gas(Player, SANDSTORM, ability::NEUTRALIZING_GAS, Weather::Clear)
}

#[test]
fn player_stench_does_not_delay_sand_stream() -> Result<()> {
    gas(Player, SANDSTORM, ability::STENCH, Weather::Sandstorm)
}

#[test]
fn player_faster_snow_warning_yields_to_drought() -> Result<()> {
    entry(Player, HAIL, SUNNY_DAY, item::ICY_ROCK)
}

#[test]
fn player_faster_snow_warning_yields_to_drizzle() -> Result<()> {
    entry(Player, HAIL, RAIN_DANCE, item::ICY_ROCK)
}

#[test]
fn player_faster_snow_warning_yields_to_sand_stream() -> Result<()> {
    entry(Player, HAIL, SANDSTORM, item::ICY_ROCK)
}

#[test]
fn player_sunny_day_overwrites_faster_hail() -> Result<()> {
    actions(Player, HAIL, SUNNY_DAY, false)
}

#[test]
fn player_hail_overwrites_sunny_day_in_trick_room() -> Result<()> {
    actions(Player, HAIL, SUNNY_DAY, true)
}

#[test]
fn player_neutralizing_gas_delays_snow_warning_until_koffing_leaves() -> Result<()> {
    gas(Player, HAIL, ability::NEUTRALIZING_GAS, Weather::Clear)
}

#[test]
fn player_stench_does_not_delay_snow_warning() -> Result<()> {
    gas(Player, HAIL, ability::STENCH, Weather::Hail)
}

#[test]
fn opponent_faster_drought_yields_to_drizzle() -> Result<()> {
    entry(Opponent, SUNNY_DAY, RAIN_DANCE, item::HEAT_ROCK)
}

#[test]
fn opponent_faster_drought_yields_to_sand_stream() -> Result<()> {
    entry(Opponent, SUNNY_DAY, SANDSTORM, item::HEAT_ROCK)
}

#[test]
fn opponent_faster_drought_yields_to_snow_warning() -> Result<()> {
    entry(Opponent, SUNNY_DAY, HAIL, item::HEAT_ROCK)
}

#[test]
fn opponent_rain_dance_overwrites_faster_sunny_day() -> Result<()> {
    actions(Opponent, SUNNY_DAY, RAIN_DANCE, false)
}

#[test]
fn opponent_sunny_day_overwrites_rain_dance_in_trick_room() -> Result<()> {
    actions(Opponent, SUNNY_DAY, RAIN_DANCE, true)
}

#[test]
fn opponent_neutralizing_gas_delays_drought_until_koffing_leaves() -> Result<()> {
    gas(
        Opponent,
        SUNNY_DAY,
        ability::NEUTRALIZING_GAS,
        Weather::Clear,
    )
}

#[test]
fn opponent_stench_does_not_delay_drought() -> Result<()> {
    gas(Opponent, SUNNY_DAY, ability::STENCH, Weather::Sun)
}

#[test]
fn opponent_faster_drizzle_yields_to_drought() -> Result<()> {
    entry(Opponent, RAIN_DANCE, SUNNY_DAY, item::DAMP_ROCK)
}

#[test]
fn opponent_faster_drizzle_yields_to_sand_stream() -> Result<()> {
    entry(Opponent, RAIN_DANCE, SANDSTORM, item::DAMP_ROCK)
}

#[test]
fn opponent_faster_drizzle_yields_to_snow_warning() -> Result<()> {
    entry(Opponent, RAIN_DANCE, HAIL, item::DAMP_ROCK)
}

#[test]
fn opponent_sandstorm_overwrites_faster_rain_dance() -> Result<()> {
    actions(Opponent, RAIN_DANCE, SANDSTORM, false)
}

#[test]
fn opponent_rain_dance_overwrites_sandstorm_in_trick_room() -> Result<()> {
    actions(Opponent, RAIN_DANCE, SANDSTORM, true)
}

#[test]
fn opponent_neutralizing_gas_delays_drizzle_until_koffing_leaves() -> Result<()> {
    gas(
        Opponent,
        RAIN_DANCE,
        ability::NEUTRALIZING_GAS,
        Weather::Clear,
    )
}

#[test]
fn opponent_stench_does_not_delay_drizzle() -> Result<()> {
    gas(Opponent, RAIN_DANCE, ability::STENCH, Weather::Rain)
}

#[test]
fn opponent_faster_sand_stream_yields_to_drought() -> Result<()> {
    entry(Opponent, SANDSTORM, SUNNY_DAY, item::SMOOTH_ROCK)
}

#[test]
fn opponent_faster_sand_stream_yields_to_drizzle() -> Result<()> {
    entry(Opponent, SANDSTORM, RAIN_DANCE, item::SMOOTH_ROCK)
}

#[test]
fn opponent_faster_sand_stream_yields_to_snow_warning() -> Result<()> {
    entry(Opponent, SANDSTORM, HAIL, item::SMOOTH_ROCK)
}

#[test]
fn opponent_hail_overwrites_faster_sandstorm() -> Result<()> {
    actions(Opponent, SANDSTORM, HAIL, false)
}

#[test]
fn opponent_sandstorm_overwrites_hail_in_trick_room() -> Result<()> {
    actions(Opponent, SANDSTORM, HAIL, true)
}

#[test]
fn opponent_neutralizing_gas_delays_sand_stream_until_koffing_leaves() -> Result<()> {
    gas(
        Opponent,
        SANDSTORM,
        ability::NEUTRALIZING_GAS,
        Weather::Clear,
    )
}

#[test]
fn opponent_stench_does_not_delay_sand_stream() -> Result<()> {
    gas(Opponent, SANDSTORM, ability::STENCH, Weather::Sandstorm)
}

#[test]
fn opponent_faster_snow_warning_yields_to_drought() -> Result<()> {
    entry(Opponent, HAIL, SUNNY_DAY, item::ICY_ROCK)
}

#[test]
fn opponent_faster_snow_warning_yields_to_drizzle() -> Result<()> {
    entry(Opponent, HAIL, RAIN_DANCE, item::ICY_ROCK)
}

#[test]
fn opponent_faster_snow_warning_yields_to_sand_stream() -> Result<()> {
    entry(Opponent, HAIL, SANDSTORM, item::ICY_ROCK)
}

#[test]
fn opponent_sunny_day_overwrites_faster_hail() -> Result<()> {
    actions(Opponent, HAIL, SUNNY_DAY, false)
}

#[test]
fn opponent_hail_overwrites_sunny_day_in_trick_room() -> Result<()> {
    actions(Opponent, HAIL, SUNNY_DAY, true)
}

#[test]
fn opponent_neutralizing_gas_delays_snow_warning_until_koffing_leaves() -> Result<()> {
    gas(Opponent, HAIL, ability::NEUTRALIZING_GAS, Weather::Clear)
}

#[test]
fn opponent_stench_does_not_delay_snow_warning() -> Result<()> {
    gas(Opponent, HAIL, ability::STENCH, Weather::Hail)
}
