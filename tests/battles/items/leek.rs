use crate::support::items::critical_item;
use pc_test_suite::prelude::*;

#[test]
fn critical_hit_on_roll_11() -> Result<()> {
    critical_item(FARFETCH_D, item::LEEK, 11, true)
}

#[test]
fn ordinary_hit_on_roll_12() -> Result<()> {
    critical_item(FARFETCH_D, item::LEEK, 12, false)
}

#[test]
fn ordinary_hit_without_the_item() -> Result<()> {
    critical_item(FARFETCH_D, item::NO_ITEM, 11, false)
}

#[test]
fn no_bonus_for_eevee() -> Result<()> {
    critical_item(EEVEE, item::LEEK, 11, false)
}

#[test]
fn also_works_for_sirfetchd() -> Result<()> {
    critical_item(SIRFETCH_D, item::LEEK, 11, true)
}
