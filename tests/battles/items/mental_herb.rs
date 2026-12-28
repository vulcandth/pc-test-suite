use crate::support::items::attracts;
use pc_test_suite::prelude::*;

#[test]
fn cures_infatuation() -> Result<()> {
    let b = attracts(item::MENTAL_HERB, true)?;
    assert!(!b.opponent().attracted());
    Ok(())
}

#[test]
fn infatuation_persists_without_the_herb() -> Result<()> {
    let b = attracts(item::NO_ITEM, true)?;
    assert!(b.opponent().attracted());
    Ok(())
}

#[test]
fn the_cure_consumes_the_herb() -> Result<()> {
    let b = attracts(item::MENTAL_HERB, true)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn keeps_the_herb_after_a_failed_attract() -> Result<()> {
    let b = attracts(item::MENTAL_HERB, false)?;
    assert_eq!(b.opponent().item, item::MENTAL_HERB);
    Ok(())
}

#[test]
fn permits_a_different_move_after_encore() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH, TACKLE]).item(item::MENTAL_HERB),
        mon(SNORLAX, [ENCORE]),
    )?;
    b.turn(SPLASH, ENCORE)?;
    b.check_action(Player, TACKLE)?;
    Ok(())
}
