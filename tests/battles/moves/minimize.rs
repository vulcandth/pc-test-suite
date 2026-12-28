use crate::support::moves::check_stage;
use pc_test_suite::prelude::*;

#[test]
fn raises_evasion_two_stages() -> Result<()> {
    check_stage(MINIMIZE, Evasion, 2)
}

#[test]
fn evasion_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Evasion, 0)
}
