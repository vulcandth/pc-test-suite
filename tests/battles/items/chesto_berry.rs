use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_sleep() -> Result<()> {
    let b = inflict(item::CHESTO_BERRY, SPORE)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn sleep_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, SPORE)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::CHESTO_BERRY, SPORE)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::CHESTO_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::CHESTO_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_burn() -> Result<()> {
    let b = inflict(item::CHESTO_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}
