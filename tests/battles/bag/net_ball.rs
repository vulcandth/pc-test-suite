use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn increases_the_rate_for_water() -> Result<()> {
    target(SQUIRTLE, item::NET_BALL, 52)
}

#[test]
fn increases_the_rate_for_bug() -> Result<()> {
    target(SCYTHER, item::NET_BALL, 52)
}

#[test]
fn no_bonus_for_normal() -> Result<()> {
    target(EEVEE, item::NET_BALL, 15)
}
