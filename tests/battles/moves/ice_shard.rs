use crate::support::moves::priority;
use pc_test_suite::prelude::*;

#[test]
fn precedes_a_faster_attack_at_normal_priority() -> Result<()> {
    priority(ICE_SHARD, TACKLE, Player)
}

#[test]
fn speed_decides_at_equal_priority() -> Result<()> {
    priority(ICE_SHARD, ICE_SHARD, Opponent)
}
