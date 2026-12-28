use crate::support::moves::priority;
use pc_test_suite::prelude::*;

#[test]
fn precedes_a_faster_attack_at_normal_priority() -> Result<()> {
    priority(MACH_PUNCH, TACKLE, Player)
}

#[test]
fn speed_decides_at_equal_priority() -> Result<()> {
    priority(MACH_PUNCH, MACH_PUNCH, Opponent)
}
