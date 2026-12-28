use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::BURN_HEAL, Status::Burn)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::BURN_HEAL, Status::Poison)
}
