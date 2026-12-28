use crate::support::items::trap_item;
use pc_test_suite::prelude::*;

#[test]
fn wrap_removes_a_sixth_each_turn() -> Result<()> {
    let (_b, t) = trap_item(item::BINDING_BAND)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 6);
    Ok(())
}

#[test]
fn wrap_removes_an_eighth_without_the_band() -> Result<()> {
    let (_b, t) = trap_item(item::NO_ITEM)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 8);
    Ok(())
}

#[test]
fn does_not_extend_the_trap() -> Result<()> {
    let (b, _) = trap_item(item::BINDING_BAND)?;
    assert!((3..=4).contains(&b.opponent().wrap_turns));
    Ok(())
}
