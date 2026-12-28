use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::AWAKENING, Status::Sleep(3))
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::AWAKENING, Status::Poison)
}
