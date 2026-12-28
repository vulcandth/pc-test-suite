use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

#[test]
fn raises_special_defense_at_quarter_hp() -> Result<()> {
    let b = at_hp(item::APICOT_BERRY, 32)?;
    assert_eq!(b.player().stage(SpDefense), 1);
    Ok(())
}

#[test]
fn no_boost_one_hp_above_the_limit() -> Result<()> {
    let b = at_hp(item::APICOT_BERRY, 33)?;
    assert_eq!(b.player().stage(SpDefense), 0);
    Ok(())
}

#[test]
fn one_boost_consumes_the_berry() -> Result<()> {
    let b = at_hp(item::APICOT_BERRY, 32)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let b = at_hp(item::APICOT_BERRY, 33)?;
    assert_eq!(b.player().item, item::APICOT_BERRY);
    Ok(())
}
