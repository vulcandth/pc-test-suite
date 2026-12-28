use crate::support::items::on_hit;
use pc_test_suite::prelude::*;

#[test]
fn raises_special_defense_after_a_special_hit() -> Result<()> {
    let b = on_hit(item::MARANGABERRY, WATER_GUN)?;
    assert_eq!(b.opponent().stage(SpDefense), 1);
    Ok(())
}

#[test]
fn no_boost_after_a_physical_hit() -> Result<()> {
    let b = on_hit(item::MARANGABERRY, TACKLE)?;
    assert_eq!(b.opponent().stage(SpDefense), 0);
    Ok(())
}

#[test]
fn consumed_after_a_special_hit() -> Result<()> {
    let b = on_hit(item::MARANGABERRY, WATER_GUN)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn kept_after_a_physical_hit() -> Result<()> {
    let b = on_hit(item::MARANGABERRY, TACKLE)?;
    assert_eq!(b.opponent().item, item::MARANGABERRY);
    Ok(())
}
