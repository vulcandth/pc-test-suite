use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn multiplies_the_rate_by_five_on_the_first_turn() -> Result<()> {
    rate(wild(), item::QUICK_BALL, 75)
}

#[test]
fn no_bonus_on_the_second_turn() -> Result<()> {
    let mut b = wild().bag([(item::QUICK_BALL, 1)]).start()?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(use_item(item::QUICK_BALL), SPLASH)?;
    assert_eq!(t.catch_rate, Some(15));
    Ok(())
}
