use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_freeze() -> Result<()> {
    let b = inflict(item::ASPEAR_BERRY, ICE_BEAM)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn freeze_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, ICE_BEAM)?;
    assert_eq!(b.opponent().status, Status::Freeze);
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::ASPEAR_BERRY, ICE_BEAM)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::ASPEAR_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::ASPEAR_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_burn() -> Result<()> {
    let b = inflict(item::ASPEAR_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}
