use crate::support::items::choice;
use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_physical_moves() -> Result<()> {
    item_power(item::CHOICE_BAND, TACKLE, Physical(60))
}

#[test]
fn no_boost_for_special_moves() -> Result<()> {
    item_power(item::CHOICE_BAND, WATER_GUN, Special(40))
}

#[test]
fn can_repeat_the_first_move() -> Result<()> {
    let b = choice(item::CHOICE_BAND)?;
    assert_eq!(
        b.fight_menu(Player)?.actions.first(),
        Some(&Action::Move(TACKLE))
    );
    b.check_action(Player, TACKLE)?;
    Ok(())
}

#[test]
fn cannot_select_a_different_move() -> Result<()> {
    let b = choice(item::CHOICE_BAND)?;
    let e = b.check_action(Player, WATER_GUN).unwrap_err();
    assert!(e.to_string().contains("Choice item lock"));
    Ok(())
}

#[test]
fn a_switch_clears_the_move_restriction() -> Result<()> {
    let mut b = choice(item::CHOICE_BAND)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(switch(1), SPLASH)?;
    b.check_action(Player, WATER_GUN)?;
    Ok(())
}
