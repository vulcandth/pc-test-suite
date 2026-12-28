use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn a_healthy_member_does_not_use_the_item() -> Result<()> {
    bag::wrong_status(item::HEAL_POWDER, Status::Healthy)
}

#[test]
fn cures_poison() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Poison)
}

#[test]
fn cures_toxic() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Toxic)
}

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Burn)
}

#[test]
fn cures_freeze() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Freeze)
}

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Sleep(3))
}

#[test]
fn cures_paralysis() -> Result<()> {
    bag::cure(item::HEAL_POWDER, Status::Paralysis)
}

#[test]
fn decreases_friendship() -> Result<()> {
    let b = bag::apply(
        mon(MEW, [SPLASH]).status(Status::Burn).happiness(70),
        item::HEAL_POWDER,
    )?;
    assert!(b.happiness(Player, 1)? < 70);
    Ok(())
}
