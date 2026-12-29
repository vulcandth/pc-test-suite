use crate::support::items::choice;
use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
};
use pc_test_suite::prelude::*;

#[test]
fn boosts_special_moves() -> Result<()> {
    item_power(item::CHOICE_SPECS, WATER_GUN, Special(60))
}

#[test]
fn no_boost_for_physical_moves() -> Result<()> {
    item_power(item::CHOICE_SPECS, TACKLE, Physical(40))
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn can_repeat_the_first_move() -> Result<()> {
    let b = choice(item::CHOICE_SPECS)?;
    assert_eq!(
        b.fight_menu(Player)?.actions.first(),
        Some(&Action::Move(TACKLE))
    );
    b.check_action(Player, TACKLE)?;
    Ok(())
}

#[test]
fn cannot_select_a_different_move() -> Result<()> {
    let b = choice(item::CHOICE_SPECS)?;
    let e = b.check_action(Player, WATER_GUN).unwrap_err();
    assert!(e.to_string().contains("Choice item lock"));
    Ok(())
}

#[test]
fn a_switch_clears_the_move_restriction() -> Result<()> {
    let mut b = choice(item::CHOICE_SPECS)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(switch(1), SPLASH)?;
    b.check_action(Player, WATER_GUN)?;
    Ok(())
}
