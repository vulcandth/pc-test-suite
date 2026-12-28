use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn a_healthy_member_does_not_use_the_item() -> Result<()> {
    bag::wrong_status(item::FULL_HEAL, Status::Healthy)
}

#[test]
fn cures_poison() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Poison)
}

#[test]
fn cures_toxic() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Toxic)
}

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Burn)
}

#[test]
fn cures_freeze() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Freeze)
}

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Sleep(3))
}

#[test]
fn cures_paralysis() -> Result<()> {
    bag::cure(item::FULL_HEAL, Status::Paralysis)
}

#[test]
fn does_not_change_friendship() -> Result<()> {
    let b = bag::apply(
        mon(MEW, [SPLASH]).status(Status::Burn).happiness(70),
        item::FULL_HEAL,
    )?;
    assert_eq!(b.happiness(Player, 1)?, 70);
    Ok(())
}
