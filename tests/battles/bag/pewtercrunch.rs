use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn a_healthy_member_does_not_use_the_item() -> Result<()> {
    bag::wrong_status(item::PEWTERCRUNCH, Status::Healthy)
}

#[test]
fn cures_poison() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Poison)
}

#[test]
fn cures_toxic() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Toxic)
}

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Burn)
}

#[test]
fn cures_freeze() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Freeze)
}

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Sleep(3))
}

#[test]
fn cures_paralysis() -> Result<()> {
    bag::cure(item::PEWTERCRUNCH, Status::Paralysis)
}
