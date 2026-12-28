use crate::support::items::trap_item;
use pc_test_suite::prelude::*;

#[test]
fn extends_wrap_to_seven_turns() -> Result<()> {
    let (b, _) = trap_item(item::GRIP_CLAW)?;
    assert_eq!(b.opponent().wrap_turns, 7);
    Ok(())
}

#[test]
fn four_or_five_turns_without_the_claw() -> Result<()> {
    let (b, _) = trap_item(item::NO_ITEM)?;
    assert!((4..=5).contains(&b.opponent().wrap_turns));
    Ok(())
}

#[test]
fn no_increase_in_residual_damage() -> Result<()> {
    let (_b, t) = trap_item(item::GRIP_CLAW)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 8);
    Ok(())
}
