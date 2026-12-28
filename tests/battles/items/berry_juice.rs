use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

#[test]
fn heals_at_half_hp() -> Result<()> {
    let b = at_hp(item::BERRY_JUICE, 65)?;
    assert_eq!(b.player().hp, 65 + 20);
    Ok(())
}

#[test]
fn waits_one_hp_above_the_limit() -> Result<()> {
    let b = at_hp(item::BERRY_JUICE, 66)?;
    assert_eq!(b.player().hp, 66);
    Ok(())
}

#[test]
fn one_heal_consumes_the_juice() -> Result<()> {
    let b = at_hp(item::BERRY_JUICE, 65)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_juice_above_the_limit() -> Result<()> {
    let b = at_hp(item::BERRY_JUICE, 66)?;
    assert_eq!(b.player().item, item::BERRY_JUICE);
    Ok(())
}
