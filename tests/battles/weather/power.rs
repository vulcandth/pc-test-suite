use super::*;

// Raichu and Mew have 120 in both attack and defense stats.
// The base damage is 22 × power / 50 + 2. Apply the weather factor last.
fn damage(side: Side, movement: Move, setup: Move, expected: u16) -> Result<()> {
    let user = mon(RAICHU, [movement, SPLASH]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, observer(MEW, setup))?;
    play(&mut b, side, SPLASH, setup)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    let hit = t.hits[0];
    assert_eq!(hit.user, side);
    assert_eq!(t.before.weather, weather(setup));
    assert!(!hit.critical);
    assert_eq!(hit.damage(), expected);
    Ok(())
}

#[test]
fn player_ember_in_clear_weather() -> Result<()> {
    damage(Player, EMBER, SPLASH, 19)
}

#[test]
fn player_ember_in_sun() -> Result<()> {
    damage(Player, EMBER, SUNNY_DAY, 28)
}

#[test]
fn player_ember_in_rain() -> Result<()> {
    damage(Player, EMBER, RAIN_DANCE, 9)
}

#[test]
fn player_ember_in_hail() -> Result<()> {
    damage(Player, EMBER, HAIL, 19)
}

#[test]
fn player_fire_punch_in_clear_weather() -> Result<()> {
    damage(Player, FIRE_PUNCH, SPLASH, 35)
}

#[test]
fn player_fire_punch_in_sun() -> Result<()> {
    damage(Player, FIRE_PUNCH, SUNNY_DAY, 52)
}

#[test]
fn player_fire_punch_in_rain() -> Result<()> {
    damage(Player, FIRE_PUNCH, RAIN_DANCE, 17)
}

#[test]
fn player_water_gun_in_clear_weather() -> Result<()> {
    damage(Player, WATER_GUN, SPLASH, 19)
}

#[test]
fn player_water_gun_in_sun() -> Result<()> {
    damage(Player, WATER_GUN, SUNNY_DAY, 9)
}

#[test]
fn player_water_gun_in_rain() -> Result<()> {
    damage(Player, WATER_GUN, RAIN_DANCE, 28)
}

#[test]
fn player_water_gun_in_sand() -> Result<()> {
    damage(Player, WATER_GUN, SANDSTORM, 19)
}

#[test]
fn player_waterfall_in_clear_weather() -> Result<()> {
    damage(Player, WATERFALL, SPLASH, 37)
}

#[test]
fn player_waterfall_in_sun() -> Result<()> {
    damage(Player, WATERFALL, SUNNY_DAY, 18)
}

#[test]
fn player_waterfall_in_rain() -> Result<()> {
    damage(Player, WATERFALL, RAIN_DANCE, 55)
}

#[test]
fn player_dragon_claw_in_clear_weather() -> Result<()> {
    damage(Player, DRAGON_CLAW, SPLASH, 37)
}

#[test]
fn player_dragon_claw_in_sun() -> Result<()> {
    damage(Player, DRAGON_CLAW, SUNNY_DAY, 37)
}

#[test]
fn player_dragon_claw_in_rain() -> Result<()> {
    damage(Player, DRAGON_CLAW, RAIN_DANCE, 37)
}

#[test]
fn opponent_ember_in_clear_weather() -> Result<()> {
    damage(Opponent, EMBER, SPLASH, 19)
}

#[test]
fn opponent_ember_in_sun() -> Result<()> {
    damage(Opponent, EMBER, SUNNY_DAY, 28)
}

#[test]
fn opponent_ember_in_rain() -> Result<()> {
    damage(Opponent, EMBER, RAIN_DANCE, 9)
}

#[test]
fn opponent_ember_in_hail() -> Result<()> {
    damage(Opponent, EMBER, HAIL, 19)
}

#[test]
fn opponent_fire_punch_in_clear_weather() -> Result<()> {
    damage(Opponent, FIRE_PUNCH, SPLASH, 35)
}

#[test]
fn opponent_fire_punch_in_sun() -> Result<()> {
    damage(Opponent, FIRE_PUNCH, SUNNY_DAY, 52)
}

#[test]
fn opponent_fire_punch_in_rain() -> Result<()> {
    damage(Opponent, FIRE_PUNCH, RAIN_DANCE, 17)
}

#[test]
fn opponent_water_gun_in_clear_weather() -> Result<()> {
    damage(Opponent, WATER_GUN, SPLASH, 19)
}

#[test]
fn opponent_water_gun_in_sun() -> Result<()> {
    damage(Opponent, WATER_GUN, SUNNY_DAY, 9)
}

#[test]
fn opponent_water_gun_in_rain() -> Result<()> {
    damage(Opponent, WATER_GUN, RAIN_DANCE, 28)
}

#[test]
fn opponent_water_gun_in_sand() -> Result<()> {
    damage(Opponent, WATER_GUN, SANDSTORM, 19)
}

#[test]
fn opponent_waterfall_in_clear_weather() -> Result<()> {
    damage(Opponent, WATERFALL, SPLASH, 37)
}

#[test]
fn opponent_waterfall_in_sun() -> Result<()> {
    damage(Opponent, WATERFALL, SUNNY_DAY, 18)
}

#[test]
fn opponent_waterfall_in_rain() -> Result<()> {
    damage(Opponent, WATERFALL, RAIN_DANCE, 55)
}

#[test]
fn opponent_dragon_claw_in_clear_weather() -> Result<()> {
    damage(Opponent, DRAGON_CLAW, SPLASH, 37)
}

#[test]
fn opponent_dragon_claw_in_sun() -> Result<()> {
    damage(Opponent, DRAGON_CLAW, SUNNY_DAY, 37)
}

#[test]
fn opponent_dragon_claw_in_rain() -> Result<()> {
    damage(Opponent, DRAGON_CLAW, RAIN_DANCE, 37)
}
