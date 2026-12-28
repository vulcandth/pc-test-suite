use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
#[ignore = "The Lure Ball rate differs from PolishedDex on 8d20fd09. See docs/regressions.md."]
fn quadruples_the_rate_with_a_rod() -> Result<()> {
    rate(wild().wild_at(WildLocation::Fishing), item::LURE_BALL, 60)
}

#[test]
fn no_bonus_on_surf() -> Result<()> {
    rate(wild().wild_at(WildLocation::Surf), item::LURE_BALL, 15)
}

#[test]
fn no_bonus_on_land() -> Result<()> {
    rate(wild(), item::LURE_BALL, 15)
}
