use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn quadruples_the_rate_for_clefairy() -> Result<()> {
    target(CLEFAIRY, item::MOON_BALL, 200)
}

#[test]
fn quadruples_the_rate_for_eevee() -> Result<()> {
    target(EEVEE, item::MOON_BALL, 60)
}

#[test]
fn no_bonus_for_squirtle() -> Result<()> {
    target(SQUIRTLE, item::MOON_BALL, 15)
}
