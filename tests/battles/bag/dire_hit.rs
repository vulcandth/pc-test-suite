use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn sets_focus_energy() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]), item::DIRE_HIT)?;
    assert!(b.player().focused());
    Ok(())
}

#[test]
fn a_second_use_fails() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .bag([(item::DIRE_HIT, 2)])
        .start()?;
    b.turn(use_item(item::DIRE_HIT), SPLASH)?;
    b.expect_refusal(use_item(item::DIRE_HIT))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::DIRE_HIT)?, 1);
    Ok(())
}
