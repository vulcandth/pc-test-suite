use TimeOfDay::{Day, Evening, Morning, Night};
use pc_test_suite::prelude::*;

fn battle(time: TimeOfDay, ability: Ability, action: Move) -> Result<Battle> {
    let player = mon(BULBASAUR, [SUNNY_DAY, RAIN_DANCE, SPLASH]).ability(ability);
    let mut b = Battle::builder(player, mon(PIKACHU, [SPLASH]))
        .time_of_day(time)
        .start()?;
    b.turn(action, SPLASH)?;
    assert_eq!(b.emulator().byte("wTimeOfDay")?, time as u8);
    Ok(b)
}

fn check_speed(time: TimeOfDay, action: Move, expected: Weather, factor: u16) -> Result<()> {
    let b = battle(time, ability::CHLOROPHYLL, action)?;
    assert_eq!(b.state().weather, expected);
    assert_eq!(b.effective_speed(Player)?, factor * b.player().speed);
    Ok(())
}

#[test]
fn doubles_speed_in_sun_in_the_morning() -> Result<()> {
    check_speed(Morning, SUNNY_DAY, Weather::Sun, 2)
}

#[test]
fn no_boost_in_clear_weather_in_the_morning() -> Result<()> {
    check_speed(Morning, SPLASH, Weather::Clear, 1)
}

#[test]
fn doubles_speed_in_sun_during_the_day() -> Result<()> {
    check_speed(Day, SUNNY_DAY, Weather::Sun, 2)
}

#[test]
fn no_boost_in_clear_weather_during_the_day() -> Result<()> {
    check_speed(Day, SPLASH, Weather::Clear, 1)
}

#[test]
fn doubles_speed_in_sun_in_the_evening() -> Result<()> {
    check_speed(Evening, SUNNY_DAY, Weather::Sun, 2)
}

#[test]
fn no_boost_in_clear_weather_in_the_evening() -> Result<()> {
    check_speed(Evening, SPLASH, Weather::Clear, 1)
}

#[test]
fn doubles_speed_in_sun_at_night() -> Result<()> {
    check_speed(Night, SUNNY_DAY, Weather::Sun, 2)
}

#[test]
fn no_boost_in_clear_weather_at_night() -> Result<()> {
    check_speed(Night, SPLASH, Weather::Clear, 1)
}

#[test]
fn rain_does_not_increase_speed() -> Result<()> {
    check_speed(Day, RAIN_DANCE, Weather::Rain, 1)
}

#[test]
fn sun_does_not_boost_a_different_ability() -> Result<()> {
    let b = battle(Day, ability::OVERGROW, SUNNY_DAY)?;
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}

#[test]
fn acts_first_with_sun() -> Result<()> {
    let mut b = battle(Day, ability::CHLOROPHYLL, SUNNY_DAY)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn acts_second_without_sun() -> Result<()> {
    let mut b = battle(Day, ability::CHLOROPHYLL, SPLASH)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Opponent);
    Ok(())
}

#[test]
fn speed_returns_to_normal_when_sun_ends() -> Result<()> {
    let mut b = battle(Day, ability::CHLOROPHYLL, SUNNY_DAY)?;
    for _ in 0..4 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.effective_speed(Player)?, b.player().speed);
    Ok(())
}

#[test]
fn speed_stays_high_until_the_last_sun_turn() -> Result<()> {
    let mut b = battle(Day, ability::CHLOROPHYLL, SUNNY_DAY)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.effective_speed(Player)?, 2 * b.player().speed);
    Ok(())
}
