use crate::support::moves::check_stage;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_two_stages() -> Result<()> {
    check_stage(SHELL_SMASH, Attack, 2)
}

#[test]
fn attack_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Attack, 0)
}

#[test]
fn raises_special_attack_two_stages() -> Result<()> {
    check_stage(SHELL_SMASH, SpAttack, 2)
}

#[test]
fn special_attack_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, SpAttack, 0)
}

#[test]
fn raises_speed_two_stages() -> Result<()> {
    check_stage(SHELL_SMASH, Speed, 2)
}

#[test]
fn speed_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Speed, 0)
}

#[test]
fn lowers_defense_one_stage() -> Result<()> {
    check_stage(SHELL_SMASH, Defense, -1)
}

#[test]
fn defense_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Defense, 0)
}

#[test]
fn lowers_special_defense_one_stage() -> Result<()> {
    check_stage(SHELL_SMASH, SpDefense, -1)
}

#[test]
fn special_defense_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, SpDefense, 0)
}
