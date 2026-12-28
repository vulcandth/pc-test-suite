use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn quadruples_the_rate_at_base_speed_100() -> Result<()> {
    target(MEW, item::FAST_BALL, 60)
}

#[test]
fn quadruples_the_rate_above_base_speed_100() -> Result<()> {
    target(SCYTHER, item::FAST_BALL, 60)
}

#[test]
fn no_bonus_below_base_speed_100() -> Result<()> {
    target(EEVEE, item::FAST_BALL, 15)
}
