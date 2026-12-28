use crate::support::moves::check_stage;
use pc_test_suite::prelude::*;

#[test]
fn raises_attack_one_stage() -> Result<()> {
    check_stage(BULK_UP, Attack, 1)
}

#[test]
fn attack_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Attack, 0)
}

#[test]
fn raises_defense_one_stage() -> Result<()> {
    check_stage(BULK_UP, Defense, 1)
}

#[test]
fn defense_stays_level_without_the_move() -> Result<()> {
    check_stage(SPLASH, Defense, 0)
}
