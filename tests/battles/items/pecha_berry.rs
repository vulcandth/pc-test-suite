use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_poison() -> Result<()> {
    let b = inflict(item::PECHA_BERRY, POISON_STING)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn poison_persists_without_the_berry() -> Result<()> {
    let b = inflict(item::NO_ITEM, POISON_STING)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn one_cure_uses_the_berry() -> Result<()> {
    let b = inflict(item::PECHA_BERRY, POISON_STING)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::PECHA_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::PECHA_BERRY);
    Ok(())
}

#[test]
fn does_not_cure_burn() -> Result<()> {
    let b = inflict(item::PECHA_BERRY, WILL_O_WISP)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn also_cures_bad_poison() -> Result<()> {
    let b = inflict(item::PECHA_BERRY, TOXIC)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
