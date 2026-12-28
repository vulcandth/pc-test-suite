use crate::support::moves::check_stage;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_one_stage() -> Result<()> {
    check_stage(DRAGON_DANCE, Attack, 1)
}

#[test]
fn attack_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Attack, 0)
}

#[test]
fn raises_speed_one_stage() -> Result<()> {
    check_stage(DRAGON_DANCE, Speed, 1)
}

#[test]
fn speed_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Speed, 0)
}
