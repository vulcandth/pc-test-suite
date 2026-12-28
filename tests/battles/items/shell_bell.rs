use crate::support::items::recovery;
use pc_test_suite::prelude::*;

#[test]
fn heals_an_eighth_of_the_damage() -> Result<()> {
    let b = recovery(item::SHELL_BELL, TACKLE)?;
    assert_eq!(
        b.player().hp - 50,
        (b.opponent().max_hp - b.opponent().hp) / 8
    );
    Ok(())
}

#[test]
fn no_recovery_without_the_bell() -> Result<()> {
    let b = recovery(item::NO_ITEM, TACKLE)?;
    assert_eq!(b.player().hp, 50);
    Ok(())
}

#[test]
fn no_recovery_against_protect() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).hp(50).item(item::SHELL_BELL),
        mon(SNORLAX, [PROTECT]),
    )?;
    b.turn(TACKLE, PROTECT)?;
    assert_eq!(b.player().hp, 50);
    Ok(())
}
