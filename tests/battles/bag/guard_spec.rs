use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn prevents_growl_on_the_turn_of_use() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [GROWL]))
        .bag([(item::GUARD_SPEC, 1)])
        .start()?;
    b.turn(use_item(item::GUARD_SPEC), GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_works_without_the_guard() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]), mon(SNORLAX, [GROWL]))?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn four_turns_remain_after_the_first_turn() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]), item::GUARD_SPEC)?;
    assert_eq!(b.player().mist, 4);
    Ok(())
}

#[test]
fn a_second_use_fails_while_the_guard_is_active() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .bag([(item::GUARD_SPEC, 2)])
        .start()?;
    b.turn(use_item(item::GUARD_SPEC), SPLASH)?;
    b.expect_refusal(use_item(item::GUARD_SPEC))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::GUARD_SPEC)?, 1);
    Ok(())
}
