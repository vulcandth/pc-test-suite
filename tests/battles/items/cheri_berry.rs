use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_paralysis() -> Result<()> {
    let b = inflict(item::CHERI_BERRY, THUNDER_WAVE)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn paralysis_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, THUNDER_WAVE)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::CHERI_BERRY, THUNDER_WAVE)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::CHERI_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::CHERI_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_burn() -> Result<()> {
    let b = inflict(item::CHERI_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}
