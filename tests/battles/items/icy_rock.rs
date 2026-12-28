use crate::support::items::weather_turns;
use pc_test_suite::prelude::*;

#[test]
fn extends_hail_to_eight_turns() -> Result<()> {
    weather_turns(item::ICY_ROCK, HAIL, 7)
}

#[test]
fn does_not_extend_sandstorm() -> Result<()> {
    weather_turns(item::ICY_ROCK, SANDSTORM, 4)
}

#[test]
fn five_turns_without_the_rock() -> Result<()> {
    weather_turns(item::NO_ITEM, HAIL, 4)
}
