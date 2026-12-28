use crate::support::moves::priority;
use pc_test_suite::prelude::*;

#[test]
fn precedes_quick_attack() -> Result<()> {
    priority(EXTREMESPEED, QUICK_ATTACK, Player)
}

#[test]
fn speed_decides_at_equal_priority() -> Result<()> {
    priority(EXTREMESPEED, EXTREMESPEED, Opponent)
}
