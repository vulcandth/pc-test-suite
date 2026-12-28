use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_paralysis() -> Result<()> {
    bag::cure(item::PARALYZEHEAL, Status::Paralysis)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::PARALYZEHEAL, Status::Poison)
}
