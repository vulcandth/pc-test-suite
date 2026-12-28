use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

#[test]
fn heals_at_quarter_hp() -> Result<()> {
    let b = at_hp(item::FIGY_BERRY, 32)?;
    assert_eq!(b.player().hp, 32 + b.player().max_hp / 3);
    Ok(())
}

#[test]
fn waits_one_hp_above_the_limit() -> Result<()> {
    let b = at_hp(item::FIGY_BERRY, 33)?;
    assert_eq!(b.player().hp, 33);
    Ok(())
}

#[test]
fn one_heal_consumes_the_berry() -> Result<()> {
    let b = at_hp(item::FIGY_BERRY, 32)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let b = at_hp(item::FIGY_BERRY, 33)?;
    assert_eq!(b.player().item, item::FIGY_BERRY);
    Ok(())
}
