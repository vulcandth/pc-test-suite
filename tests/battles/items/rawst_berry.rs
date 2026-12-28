use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_burn() -> Result<()> {
    let b = inflict(item::RAWST_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn burn_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::RAWST_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::RAWST_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::RAWST_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_poison() -> Result<()> {
    let b = inflict(item::RAWST_BERRY, POISON_STING)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}
