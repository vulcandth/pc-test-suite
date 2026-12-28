use crate::support::moves::check_stage;
use pc_test_suite::prelude::*;

#[test]
fn raises_special_attack_two_stages() -> Result<()> {
    check_stage(NASTY_PLOT, SpAttack, 2)
}

#[test]
fn special_attack_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, SpAttack, 0)
}
