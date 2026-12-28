use crate::support::items::at_hp;
use pc_test_suite::prelude::*;

fn boosts(b: &Battle) -> Vec<i8> {
    [Attack, Defense, Speed, SpAttack, SpDefense]
        .into_iter()
        .map(|s| b.player().stage(s))
        .filter(|v| *v != 0)
        .collect()
}
#[test]
fn raises_exactly_one_stat_by_two_stages() -> Result<()> {
    let b = at_hp(item::STARF_BERRY, 32)?;
    assert_eq!(boosts(&b), [2]);
    Ok(())
}

#[test]
fn does_not_raise_a_stat_above_quarter_hp() -> Result<()> {
    let b = at_hp(item::STARF_BERRY, 33)?;
    assert!(boosts(&b).is_empty());
    Ok(())
}

#[test]
fn one_boost_consumes_the_berry() -> Result<()> {
    let b = at_hp(item::STARF_BERRY, 32)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_berry_above_the_limit() -> Result<()> {
    let b = at_hp(item::STARF_BERRY, 33)?;
    assert_eq!(b.player().item, item::STARF_BERRY);
    Ok(())
}
