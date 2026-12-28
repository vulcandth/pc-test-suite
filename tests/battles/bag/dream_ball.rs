use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn sleep(status: Status, ball: Item, expected: u8) -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).status(status)).wild();
    rate(setup, ball, expected)
}

#[test]
fn multiplies_the_sleep_rate_by_four() -> Result<()> {
    sleep(Status::Sleep(3), item::DREAM_BALL, 150)
}

#[test]
fn ordinary_sleep_bonus_without_the_dream_ball() -> Result<()> {
    sleep(Status::Sleep(3), item::POKE_BALL, 37)
}

#[test]
fn no_bonus_against_an_awake_target() -> Result<()> {
    sleep(Status::Healthy, item::DREAM_BALL, 15)
}

#[test]
fn freeze_has_only_the_regular_status_bonus() -> Result<()> {
    sleep(Status::Freeze, item::DREAM_BALL, 37)
}
