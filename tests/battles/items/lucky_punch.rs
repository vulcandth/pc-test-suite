use crate::support::items::critical_item;
use pc_test_suite::prelude::*;

#[test]
fn critical_hit_on_roll_11() -> Result<()> {
    critical_item(CHANSEY, item::LUCKY_PUNCH, 11, true)
}

#[test]
fn ordinary_hit_on_roll_12() -> Result<()> {
    critical_item(CHANSEY, item::LUCKY_PUNCH, 12, false)
}

#[test]
fn ordinary_hit_without_the_item() -> Result<()> {
    critical_item(CHANSEY, item::NO_ITEM, 11, false)
}

#[test]
fn no_bonus_for_eevee() -> Result<()> {
    critical_item(EEVEE, item::LUCKY_PUNCH, 11, false)
}
