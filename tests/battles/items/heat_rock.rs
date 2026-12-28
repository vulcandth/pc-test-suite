use crate::support::items::weather_turns;
use pc_test_suite::prelude::*;

#[test]
fn extends_sunny_day_to_eight_turns() -> Result<()> {
    weather_turns(item::HEAT_ROCK, SUNNY_DAY, 7)
}

#[test]
fn does_not_extend_rain_dance() -> Result<()> {
    weather_turns(item::HEAT_ROCK, RAIN_DANCE, 4)
}

#[test]
fn five_turns_without_the_rock() -> Result<()> {
    weather_turns(item::NO_ITEM, SUNNY_DAY, 4)
}
