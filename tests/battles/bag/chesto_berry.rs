use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::CHESTO_BERRY, Status::Sleep(3))
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::CHESTO_BERRY, Status::Poison)
}
