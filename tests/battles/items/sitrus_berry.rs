use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

#[test]
fn restores_a_quarter_of_max_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(20).item(item::SITRUS_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 20 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn does_not_activate_above_half_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).hp(90).item(item::SITRUS_BERRY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 90);
    Ok(())
}

#[test]
fn heals_at_half_hp() -> Result<()> {
    let b = at_hp(item::SITRUS_BERRY, 65)?;
    assert_eq!(b.player().hp, 65 + b.player().max_hp / 4);
    Ok(())
}

#[test]
fn waits_one_hp_above_the_limit() -> Result<()> {
    let b = at_hp(item::SITRUS_BERRY, 66)?;
    assert_eq!(b.player().hp, 66);
    Ok(())
}

#[test]
fn one_heal_consumes_the_berry() -> Result<()> {
    let b = at_hp(item::SITRUS_BERRY, 65)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let b = at_hp(item::SITRUS_BERRY, 66)?;
    assert_eq!(b.player().item, item::SITRUS_BERRY);
    Ok(())
}
