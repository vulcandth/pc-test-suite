use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn stays_in_the_bag_for_a_healthy_member_at_full_hp() -> Result<()> {
    bag::full_hp(item::MAX_POTION)
}

#[test]
fn restores_all_missing_hp() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(1), item::MAX_POTION)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn leaves_burn_in_place() -> Result<()> {
    let b = bag::apply(
        mon(MEW, [SPLASH]).hp(1).status(Status::Burn),
        item::MAX_POTION,
    )?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}
