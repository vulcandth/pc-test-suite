use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn compare(player: u8, target: u8, ball: Item, expected: u8) -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(player),
        mon(EEVEE, [SPLASH]).level(target),
    )
    .wild();
    rate(setup, ball, expected)
}

fn levels(player: u8, expected: u8) -> Result<()> {
    compare(player, 10, item::LEVEL_BALL, expected)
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
fn exactly_twice_the_level_gives_four_times_the_rate() -> Result<()> {
    levels(20, 60)
}

#[test]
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
fn exactly_four_times_the_level_gives_eight_times_the_rate() -> Result<()> {
    levels(40, 120)
}

#[test]
fn more_than_four_times_the_level_gives_eight_times_the_rate() -> Result<()> {
    levels(44, 120)
}

#[test]
fn level_41_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(41, 120)
}

#[test]
fn level_42_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(42, 120)
}

#[test]
fn level_43_gives_eight_times_the_rate_against_level_10() -> Result<()> {
    levels(43, 120)
}

// Four times the target level first exceeds one byte at level 64.
#[test]
fn equal_levels_give_no_bonus_at_level_63() -> Result<()> {
    compare(63, 63, item::LEVEL_BALL, 15)
}

#[test]
#[ignore = "Four times the target level exceeds one byte. See docs/regressions.md."]
fn equal_levels_give_no_bonus_at_level_64() -> Result<()> {
    compare(64, 64, item::LEVEL_BALL, 15)
}

#[test]
#[ignore = "Four times the target level exceeds one byte. See docs/regressions.md."]
fn level_63_gets_no_bonus_against_level_64() -> Result<()> {
    compare(63, 64, item::LEVEL_BALL, 15)
}

#[test]
fn level_64_doubles_the_rate_against_level_63() -> Result<()> {
    compare(64, 63, item::LEVEL_BALL, 30)
}

#[test]
#[ignore = "Four times the target level exceeds one byte. See docs/regressions.md."]
fn level_65_doubles_the_rate_against_level_64() -> Result<()> {
    compare(65, 64, item::LEVEL_BALL, 30)
}

#[test]
fn a_poke_ball_keeps_the_base_rate_at_level_64() -> Result<()> {
    compare(64, 64, item::POKE_BALL, 15)
}

// The low bytes of 4 × 89 and 4 × 90 are 100 and 104.
#[test]
#[ignore = "Four times the target level exceeds one byte. See docs/regressions.md."]
fn level_100_doubles_the_rate_against_level_89() -> Result<()> {
    compare(100, 89, item::LEVEL_BALL, 30)
}

#[test]
fn level_100_doubles_the_rate_against_level_90() -> Result<()> {
    compare(100, 90, item::LEVEL_BALL, 30)
}
