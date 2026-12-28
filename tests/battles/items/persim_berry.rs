use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_confusion() -> Result<()> {
    let b = inflict(item::PERSIM_BERRY, CONFUSE_RAY)?;
    assert!(!b.opponent().confused());
    Ok(())
}

#[test]
fn confusion_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, CONFUSE_RAY)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::PERSIM_BERRY, CONFUSE_RAY)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::PERSIM_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::PERSIM_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_burn() -> Result<()> {
    let b = inflict(item::PERSIM_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}
