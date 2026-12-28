use crate::support::moves::priority;
use pc_test_suite::prelude::*;

#[test]
fn precedes_a_faster_attack_at_normal_priority() -> Result<()> {
    priority(AQUA_JET, TACKLE, Player)
}

#[test]
fn speed_decides_at_equal_priority() -> Result<()> {
    priority(AQUA_JET, AQUA_JET, Opponent)
}
