use crate::support::items::recovery;
use pc_test_suite::prelude::*;

#[test]
fn increases_recovery_from_giga_drain() -> Result<()> {
    let b = recovery(item::BIG_ROOT, GIGA_DRAIN)?;
    let normal = recovery(item::NO_ITEM, GIGA_DRAIN)?;
    assert!(b.player().hp > normal.player().hp);
    Ok(())
}

#[test]
fn does_not_increase_the_damage_dealt() -> Result<()> {
    let b = recovery(item::BIG_ROOT, GIGA_DRAIN)?;
    let normal = recovery(item::NO_ITEM, GIGA_DRAIN)?;
    assert_eq!(b.opponent().hp, normal.opponent().hp);
    Ok(())
}

#[test]
fn tackle_does_not_restore_hp() -> Result<()> {
    let b = recovery(item::BIG_ROOT, TACKLE)?;
    assert_eq!(b.player().hp, 50);
    Ok(())
}
