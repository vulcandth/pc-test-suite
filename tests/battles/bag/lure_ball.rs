use crate::support::capture::*;
use pc_test_suite::prelude::*;

// Upstream commit 81ab797b uses a multiplier of four only in Faithful.
#[test]
fn a_rod_gives_five_times_the_rate() -> Result<()> {
    rate(wild().wild_at(WildLocation::Fishing), item::LURE_BALL, 75)
}

#[test]
fn no_bonus_on_surf() -> Result<()> {
    rate(wild().wild_at(WildLocation::Surf), item::LURE_BALL, 15)
}

#[test]
fn no_bonus_on_land() -> Result<()> {
    rate(wild(), item::LURE_BALL, 15)
}
