use crate::support::items::attracts;
use pc_test_suite::prelude::*;

#[test]
fn returns_infatuation_to_the_user() -> Result<()> {
    let b = attracts(item::DESTINY_KNOT, true)?;
    assert!(b.player().attracted());
    Ok(())
}

#[test]
fn the_holder_remains_infatuated() -> Result<()> {
    let b = attracts(item::DESTINY_KNOT, true)?;
    assert!(b.opponent().attracted());
    Ok(())
}

#[test]
fn no_return_without_the_knot() -> Result<()> {
    let b = attracts(item::NO_ITEM, true)?;
    assert!(!b.player().attracted());
    Ok(())
}

#[test]
fn no_return_for_a_failed_attract() -> Result<()> {
    let b = attracts(item::DESTINY_KNOT, false)?;
    assert!(!b.player().attracted());
    Ok(())
}
