use crate::support::items::on_hit;
use pc_test_suite::prelude::*;

#[test]
fn damages_the_attacker_after_a_physical_hit() -> Result<()> {
    let b = on_hit(item::JABOCA_BERRY, TACKLE)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}

#[test]
fn no_recoil_after_a_special_hit() -> Result<()> {
    let b = on_hit(item::JABOCA_BERRY, WATER_GUN)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn consumed_after_a_physical_hit() -> Result<()> {
    let b = on_hit(item::JABOCA_BERRY, TACKLE)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn kept_after_a_special_hit() -> Result<()> {
    let b = on_hit(item::JABOCA_BERRY, WATER_GUN)?;
    assert_eq!(b.opponent().item, item::JABOCA_BERRY);
    Ok(())
}
