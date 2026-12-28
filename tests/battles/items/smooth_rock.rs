use crate::support::items::weather_turns;
use pc_test_suite::prelude::*;

#[test]
fn extends_sandstorm_to_eight_turns() -> Result<()> {
    weather_turns(item::SMOOTH_ROCK, SANDSTORM, 7)
}

#[test]
fn does_not_extend_hail() -> Result<()> {
    weather_turns(item::SMOOTH_ROCK, HAIL, 4)
}

#[test]
fn five_turns_without_the_rock() -> Result<()> {
    weather_turns(item::NO_ITEM, SANDSTORM, 4)
}
