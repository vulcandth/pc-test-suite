use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn outdoors(time: TimeOfDay, expected: u8) -> Result<()> {
    rate(wild().time_of_day(time), item::DUSK_BALL, expected)
}

#[test]
#[ignore = "No Dusk Ball increase outdoors on 8d20fd09. See docs/regressions.md."]
fn triples_the_rate_at_night() -> Result<()> {
    outdoors(TimeOfDay::Night, 45)
}

#[test]
#[ignore = "No Dusk Ball increase outdoors on 8d20fd09. See docs/regressions.md."]
fn triples_the_rate_in_the_evening() -> Result<()> {
    outdoors(TimeOfDay::Evening, 45)
}

#[test]
fn no_bonus_in_the_morning() -> Result<()> {
    outdoors(TimeOfDay::Morning, 15)
}

#[test]
fn no_bonus_in_daylight() -> Result<()> {
    outdoors(TimeOfDay::Day, 15)
}

#[test]
fn triples_the_rate_in_a_cave_in_daylight() -> Result<()> {
    rate(
        wild()
            .wild_at(WildLocation::Cave)
            .time_of_day(TimeOfDay::Day),
        item::DUSK_BALL,
        45,
    )
}

#[test]
fn a_cave_map_gives_the_daylight_bonus() -> Result<()> {
    rate(
        wild()
            .map(map::SILVER_CAVE_ROOM_2)
            .time_of_day(TimeOfDay::Day),
        item::DUSK_BALL,
        45,
    )
}

#[test]
fn a_route_map_gives_no_daylight_bonus() -> Result<()> {
    rate(
        wild().map(map::ROUTE_29).time_of_day(TimeOfDay::Day),
        item::DUSK_BALL,
        15,
    )
}
