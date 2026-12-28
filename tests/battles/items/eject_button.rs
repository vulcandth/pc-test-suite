use crate::support::items::forced_switch;
use pc_test_suite::prelude::*;

#[test]
fn forces_the_opponent_to_switch_after_tackle() -> Result<()> {
    let b = forced_switch(item::EJECT_BUTTON, TACKLE)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(())
}

#[test]
fn does_not_switch_the_player() -> Result<()> {
    let b = forced_switch(item::EJECT_BUTTON, TACKLE)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn a_switch_consumes_the_item() -> Result<()> {
    let b = forced_switch(item::EJECT_BUTTON, TACKLE)?;
    assert_eq!(b.party(Opponent, 1)?.item, item::NO_ITEM);
    Ok(())
}

#[test]
fn no_switch_after_growl() -> Result<()> {
    let b = forced_switch(item::EJECT_BUTTON, GROWL)?;
    assert_eq!(b.opponent().slot, 1);
    Ok(())
}

#[test]
fn keeps_the_item_after_growl() -> Result<()> {
    let b = forced_switch(item::EJECT_BUTTON, GROWL)?;
    assert_eq!(b.opponent().item, item::EJECT_BUTTON);
    Ok(())
}
