use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn stays_in_the_bag_for_a_healthy_member_at_full_hp() -> Result<()> {
    bag::full_hp(item::FULL_RESTORE)
}

#[test]
fn restores_all_missing_hp() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(1), item::FULL_RESTORE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn also_cures_burn() -> Result<()> {
    let b = bag::apply(
        mon(MEW, [SPLASH]).hp(1).status(Status::Burn),
        item::FULL_RESTORE,
    )?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
