use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::RAWST_BERRY, Status::Burn)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::RAWST_BERRY, Status::Poison)
}
