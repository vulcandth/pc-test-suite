use super::*;
use item::{DAMP_ROCK, HEAT_ROCK, ICY_ROCK, NO_ITEM, SMOOTH_ROCK};

fn duration(side: Side, movement: Move, entry: bool, rock: Item, length: u8) -> Result<()> {
    let message = match movement {
        SUNNY_DAY => "The sunlight faded.",
        RAIN_DANCE => "The rain stopped.",
        SANDSTORM => "The sandstorm subsided.",
        HAIL => "The hail stopped.",
        _ => unreachable!(),
    };
    let user = if entry {
        setter(movement)
    } else {
        mon(MEW, [movement, SPLASH])
    };
    let mut b = battle(side, user.item(rock), mon(SNORLAX, [SPLASH]))?;
    if entry {
        assert_eq!(b.state().weather, weather(movement));
        assert_eq!(b.state().weather_turns, length);
    }
    for number in 1..=length {
        let action = if !entry && number == 1 {
            movement
        } else {
            SPLASH
        };
        let t = play(&mut b, side, action, SPLASH)?;
        let expected = if number == length {
            Weather::Clear
        } else {
            weather(movement)
        };
        assert_eq!(t.after.weather, expected, "turn {number}");
        assert_eq!(t.after.weather_turns, length - number, "turn {number}");
        assert_eq!(
            t.messages.contains(message),
            number == length,
            "turn {number}"
        );
        assert_eq!(t.after.active(side).item, rock);
    }
    Ok(())
}

fn repeat(side: Side, movement: Move, rock: Item, entry: bool) -> Result<()> {
    let team = [mon(MEW, [movement, SPLASH]), setter(movement).item(rock)];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, movement, SPLASH)?;
    let action = if entry { switch(2) } else { movement.into() };
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.before.weather_turns, 4);
    assert_eq!(t.after.weather, weather(movement));
    assert_eq!(t.after.weather_turns, 3);
    if !entry {
        t.messages.assert_contains("But it failed");
    }
    Ok(())
}

#[test]
fn player_sunny_day_lasts_five_turns() -> Result<()> {
    duration(Player, SUNNY_DAY, false, NO_ITEM, 5)
}

#[test]
fn player_heat_rock_extends_sunny_day_to_eight_turns() -> Result<()> {
    duration(Player, SUNNY_DAY, false, HEAT_ROCK, 8)
}

#[test]
fn player_drought_lasts_five_turns() -> Result<()> {
    duration(Player, SUNNY_DAY, true, NO_ITEM, 5)
}

#[test]
fn player_heat_rock_extends_drought_to_eight_turns() -> Result<()> {
    duration(Player, SUNNY_DAY, true, HEAT_ROCK, 8)
}

#[test]
fn player_sunny_day_cannot_renew_sun() -> Result<()> {
    repeat(Player, SUNNY_DAY, NO_ITEM, false)
}

#[test]
fn player_drought_cannot_renew_sun_with_heat_rock() -> Result<()> {
    repeat(Player, SUNNY_DAY, HEAT_ROCK, true)
}

#[test]
fn player_rain_dance_lasts_five_turns() -> Result<()> {
    duration(Player, RAIN_DANCE, false, NO_ITEM, 5)
}

#[test]
fn player_damp_rock_extends_rain_dance_to_eight_turns() -> Result<()> {
    duration(Player, RAIN_DANCE, false, DAMP_ROCK, 8)
}

#[test]
fn player_drizzle_lasts_five_turns() -> Result<()> {
    duration(Player, RAIN_DANCE, true, NO_ITEM, 5)
}

#[test]
fn player_damp_rock_extends_drizzle_to_eight_turns() -> Result<()> {
    duration(Player, RAIN_DANCE, true, DAMP_ROCK, 8)
}

#[test]
fn player_rain_dance_cannot_renew_rain() -> Result<()> {
    repeat(Player, RAIN_DANCE, NO_ITEM, false)
}

#[test]
fn player_drizzle_cannot_renew_rain_with_damp_rock() -> Result<()> {
    repeat(Player, RAIN_DANCE, DAMP_ROCK, true)
}

#[test]
fn player_sandstorm_lasts_five_turns() -> Result<()> {
    duration(Player, SANDSTORM, false, NO_ITEM, 5)
}

#[test]
fn player_smooth_rock_extends_sandstorm_to_eight_turns() -> Result<()> {
    duration(Player, SANDSTORM, false, SMOOTH_ROCK, 8)
}

#[test]
fn player_sand_stream_lasts_five_turns() -> Result<()> {
    duration(Player, SANDSTORM, true, NO_ITEM, 5)
}

#[test]
fn player_smooth_rock_extends_sand_stream_to_eight_turns() -> Result<()> {
    duration(Player, SANDSTORM, true, SMOOTH_ROCK, 8)
}

#[test]
fn player_sandstorm_cannot_renew_sand() -> Result<()> {
    repeat(Player, SANDSTORM, NO_ITEM, false)
}

#[test]
fn player_sand_stream_cannot_renew_sand_with_smooth_rock() -> Result<()> {
    repeat(Player, SANDSTORM, SMOOTH_ROCK, true)
}

#[test]
fn player_hail_lasts_five_turns() -> Result<()> {
    duration(Player, HAIL, false, NO_ITEM, 5)
}

#[test]
fn player_icy_rock_extends_hail_to_eight_turns() -> Result<()> {
    duration(Player, HAIL, false, ICY_ROCK, 8)
}

#[test]
fn player_snow_warning_lasts_five_turns() -> Result<()> {
    duration(Player, HAIL, true, NO_ITEM, 5)
}

#[test]
fn player_icy_rock_extends_snow_warning_to_eight_turns() -> Result<()> {
    duration(Player, HAIL, true, ICY_ROCK, 8)
}

#[test]
fn player_hail_cannot_renew_hail() -> Result<()> {
    repeat(Player, HAIL, NO_ITEM, false)
}

#[test]
fn player_snow_warning_cannot_renew_hail_with_icy_rock() -> Result<()> {
    repeat(Player, HAIL, ICY_ROCK, true)
}

#[test]
fn opponent_sunny_day_lasts_five_turns() -> Result<()> {
    duration(Opponent, SUNNY_DAY, false, NO_ITEM, 5)
}

#[test]
fn opponent_heat_rock_extends_sunny_day_to_eight_turns() -> Result<()> {
    duration(Opponent, SUNNY_DAY, false, HEAT_ROCK, 8)
}

#[test]
fn opponent_drought_lasts_five_turns() -> Result<()> {
    duration(Opponent, SUNNY_DAY, true, NO_ITEM, 5)
}

#[test]
fn opponent_heat_rock_extends_drought_to_eight_turns() -> Result<()> {
    duration(Opponent, SUNNY_DAY, true, HEAT_ROCK, 8)
}

#[test]
fn opponent_sunny_day_cannot_renew_sun() -> Result<()> {
    repeat(Opponent, SUNNY_DAY, NO_ITEM, false)
}

#[test]
fn opponent_drought_cannot_renew_sun_with_heat_rock() -> Result<()> {
    repeat(Opponent, SUNNY_DAY, HEAT_ROCK, true)
}

#[test]
fn opponent_rain_dance_lasts_five_turns() -> Result<()> {
    duration(Opponent, RAIN_DANCE, false, NO_ITEM, 5)
}

#[test]
fn opponent_damp_rock_extends_rain_dance_to_eight_turns() -> Result<()> {
    duration(Opponent, RAIN_DANCE, false, DAMP_ROCK, 8)
}

#[test]
fn opponent_drizzle_lasts_five_turns() -> Result<()> {
    duration(Opponent, RAIN_DANCE, true, NO_ITEM, 5)
}

#[test]
fn opponent_damp_rock_extends_drizzle_to_eight_turns() -> Result<()> {
    duration(Opponent, RAIN_DANCE, true, DAMP_ROCK, 8)
}

#[test]
fn opponent_rain_dance_cannot_renew_rain() -> Result<()> {
    repeat(Opponent, RAIN_DANCE, NO_ITEM, false)
}

#[test]
fn opponent_drizzle_cannot_renew_rain_with_damp_rock() -> Result<()> {
    repeat(Opponent, RAIN_DANCE, DAMP_ROCK, true)
}

#[test]
fn opponent_sandstorm_lasts_five_turns() -> Result<()> {
    duration(Opponent, SANDSTORM, false, NO_ITEM, 5)
}

#[test]
fn opponent_smooth_rock_extends_sandstorm_to_eight_turns() -> Result<()> {
    duration(Opponent, SANDSTORM, false, SMOOTH_ROCK, 8)
}

#[test]
fn opponent_sand_stream_lasts_five_turns() -> Result<()> {
    duration(Opponent, SANDSTORM, true, NO_ITEM, 5)
}

#[test]
fn opponent_smooth_rock_extends_sand_stream_to_eight_turns() -> Result<()> {
    duration(Opponent, SANDSTORM, true, SMOOTH_ROCK, 8)
}

#[test]
fn opponent_sandstorm_cannot_renew_sand() -> Result<()> {
    repeat(Opponent, SANDSTORM, NO_ITEM, false)
}

#[test]
fn opponent_sand_stream_cannot_renew_sand_with_smooth_rock() -> Result<()> {
    repeat(Opponent, SANDSTORM, SMOOTH_ROCK, true)
}

#[test]
fn opponent_hail_lasts_five_turns() -> Result<()> {
    duration(Opponent, HAIL, false, NO_ITEM, 5)
}

#[test]
fn opponent_icy_rock_extends_hail_to_eight_turns() -> Result<()> {
    duration(Opponent, HAIL, false, ICY_ROCK, 8)
}

#[test]
fn opponent_snow_warning_lasts_five_turns() -> Result<()> {
    duration(Opponent, HAIL, true, NO_ITEM, 5)
}

#[test]
fn opponent_icy_rock_extends_snow_warning_to_eight_turns() -> Result<()> {
    duration(Opponent, HAIL, true, ICY_ROCK, 8)
}

#[test]
fn opponent_hail_cannot_renew_hail() -> Result<()> {
    repeat(Opponent, HAIL, NO_ITEM, false)
}

#[test]
fn opponent_snow_warning_cannot_renew_hail_with_icy_rock() -> Result<()> {
    repeat(Opponent, HAIL, ICY_ROCK, true)
}
