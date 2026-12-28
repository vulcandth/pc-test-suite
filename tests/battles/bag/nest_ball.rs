use crate::support::capture::*;
use pc_test_suite::prelude::*;

fn target_level(level: u8, expected: u8) -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).level(level)).wild();
    rate(setup, item::NEST_BALL, expected)
}

#[test]
fn quadruples_the_rate_at_level_21() -> Result<()> {
    target_level(21, 60)
}

#[test]
fn doubles_the_rate_at_level_31() -> Result<()> {
    target_level(31, 30)
}

#[test]
fn no_bonus_at_level_36() -> Result<()> {
    target_level(36, 15)
}

#[test]
fn no_bonus_at_level_50() -> Result<()> {
    target_level(50, 15)
}
