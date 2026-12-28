use crate::support::items::check_mail;
use pc_test_suite::prelude::*;

#[test]
fn knock_off_removes_a_metal_coat_but_leaves_mail() -> Result<()> {
    check_mail(item::PORTRAITMAIL, KNOCK_OFF)
}

#[test]
fn thief_takes_a_metal_coat_but_leaves_mail() -> Result<()> {
    check_mail(item::PORTRAITMAIL, THIEF)
}

#[test]
fn trick_exchanges_a_metal_coat_but_leaves_mail() -> Result<()> {
    crate::support::items::trick_mail(item::PORTRAITMAIL)
}
