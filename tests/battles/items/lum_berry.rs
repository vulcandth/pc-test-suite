use crate::support::items::inflict;
use pc_test_suite::prelude::*;

#[test]
fn cures_burn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH])
            .item(item::LUM_BERRY)
            .status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn burn_persists_without_lum_berry() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn stays_unused_on_a_healthy_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::LUM_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::LUM_BERRY);
    Ok(())
}

#[test]
fn cures_confusion() -> Result<()> {
    let b = inflict(item::LUM_BERRY, CONFUSE_RAY)?;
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
    let b = inflict(item::LUM_BERRY, CONFUSE_RAY)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_after_splash() -> Result<()> {
    let b = inflict(item::LUM_BERRY, SPLASH)?;
    assert_eq!(b.opponent().item, item::LUM_BERRY);
    Ok(())
}

#[test]
fn cures_paralysis() -> Result<()> {
    let b = inflict(item::LUM_BERRY, THUNDER_WAVE)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn cures_freeze() -> Result<()> {
    let b = inflict(item::LUM_BERRY, ICE_BEAM)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn cures_poison() -> Result<()> {
    let b = inflict(item::LUM_BERRY, POISON_STING)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn cures_bad_poison() -> Result<()> {
    let b = inflict(item::LUM_BERRY, TOXIC)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn cures_sleep() -> Result<()> {
    let b = inflict(item::LUM_BERRY, SPORE)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
