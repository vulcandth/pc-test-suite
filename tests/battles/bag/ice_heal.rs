use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_freeze() -> Result<()> {
    bag::cure(item::ICE_HEAL, Status::Freeze)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::ICE_HEAL, Status::Poison)
}
