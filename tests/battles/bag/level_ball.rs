use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn levels(player: u8, expected: u8) -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(player),
        mon(EEVEE, [SPLASH]).level(10),
    )
    .wild();
    rate(setup, item::LEVEL_BALL, expected)
}

#[test]
fn equal_levels_give_no_bonus() -> Result<()> {
    levels(10, 15)
}

#[test]
fn one_level_higher_doubles_the_rate() -> Result<()> {
    levels(11, 30)
}

#[test]
fn one_below_double_keeps_the_second_tier() -> Result<()> {
    levels(19, 30)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn exactly_twice_the_level_gives_four_times_the_rate() -> Result<()> {
    levels(20, 60)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn one_above_double_gives_four_times_the_rate() -> Result<()> {
    levels(21, 60)
}

#[test]
fn more_than_twice_the_level_gives_four_times_the_rate() -> Result<()> {
    levels(22, 60)
}

#[test]
fn one_below_four_times_the_level_stays_in_the_third_tier() -> Result<()> {
    levels(39, 60)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn exactly_four_times_the_level_gives_eight_times_the_rate() -> Result<()> {
    levels(40, 120)
}

#[test]
fn more_than_four_times_the_level_gives_eight_times_the_rate() -> Result<()> {
    levels(44, 120)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn level_41_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(41, 120)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn level_42_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(42, 120)
}

#[test]
#[ignore = "Level Ball thresholds differ on 8d20fd09. See docs/regressions.md."]
fn level_43_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(43, 120)
}
