use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn increases_the_rate_for_snorlax() -> Result<()> {
    target(SNORLAX, item::HEAVY_BALL, 21)
}

#[test]
fn decreases_the_rate_for_eevee() -> Result<()> {
    target(EEVEE, item::HEAVY_BALL, 8)
}

#[test]
fn a_failed_throw_keeps_the_original_rate() -> Result<()> {
    let mut b = wild()
        .bag([(item::HEAVY_BALL, 1), (item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls([255])
        .turn(use_item(item::HEAVY_BALL), SPLASH)?;
    let t = b.turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.catch_rate, Some(15));
    Ok(())
}
