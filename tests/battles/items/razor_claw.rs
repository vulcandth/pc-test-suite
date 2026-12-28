use crate::support::items::critical_item;
use pc_test_suite::prelude::*;

#[test]
fn critical_hit_on_roll_2() -> Result<()> {
    critical_item(EEVEE, item::RAZOR_CLAW, 2, true)
}

#[test]
fn ordinary_hit_on_roll_3() -> Result<()> {
    critical_item(EEVEE, item::RAZOR_CLAW, 3, false)
}

#[test]
fn ordinary_hit_without_the_item() -> Result<()> {
    critical_item(EEVEE, item::NO_ITEM, 2, false)
}
