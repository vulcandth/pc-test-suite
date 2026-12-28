use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

#[test]
fn restores_ten_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 30);
    Ok(())
}

#[test]
fn is_consumed() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn healthy_holder_keeps_its_berry() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::ORAN_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().item, item::ORAN_BERRY);
    Ok(())
}

#[test]
fn heals_at_half_hp() -> Result<()> {
    let b = at_hp(item::ORAN_BERRY, 65)?;
    assert_eq!(b.player().hp, 65 + 10);
    Ok(())
}

#[test]
fn waits_one_hp_above_the_limit() -> Result<()> {
    let b = at_hp(item::ORAN_BERRY, 66)?;
    assert_eq!(b.player().hp, 66);
    Ok(())
}

#[test]
fn one_heal_consumes_the_berry() -> Result<()> {
    let b = at_hp(item::ORAN_BERRY, 65)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let b = at_hp(item::ORAN_BERRY, 66)?;
    assert_eq!(b.player().item, item::ORAN_BERRY);
    Ok(())
}
