use crate::support::items::weather_turns;
use pc_test_suite::prelude::*;

#[test]
fn extends_rain_dance_to_eight_turns() -> Result<()> {
    weather_turns(item::DAMP_ROCK, RAIN_DANCE, 7)
}

#[test]
fn does_not_extend_sunny_day() -> Result<()> {
    weather_turns(item::DAMP_ROCK, SUNNY_DAY, 4)
}

#[test]
fn five_turns_without_the_rock() -> Result<()> {
    weather_turns(item::NO_ITEM, RAIN_DANCE, 4)
}
