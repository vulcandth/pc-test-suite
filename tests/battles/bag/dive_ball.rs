use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn increases_the_rate_on_surf() -> Result<()> {
    rate(wild().wild_at(WildLocation::Surf), item::DIVE_BALL, 52)
}

#[test]
fn increases_the_rate_with_a_rod() -> Result<()> {
    rate(wild().wild_at(WildLocation::Fishing), item::DIVE_BALL, 52)
}

#[test]
fn no_bonus_on_land() -> Result<()> {
    rate(wild(), item::DIVE_BALL, 15)
}
