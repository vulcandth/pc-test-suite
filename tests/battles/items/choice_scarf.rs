use crate::support::items::choice;
use pc_test_suite::prelude::*;

#[test]
fn can_reverse_speed_order() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::CHOICE_SCARF),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn eevee_moves_second_without_choice_scarf() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn can_repeat_the_first_move() -> Result<()> {
    let b = choice(item::CHOICE_SCARF)?;
    assert_eq!(
        b.fight_menu(Player)?.actions.first(),
        Some(&Action::Move(TACKLE))
    );
    b.check_action(Player, TACKLE)?;
    Ok(())
}

#[test]
fn cannot_select_a_different_move() -> Result<()> {
    let b = choice(item::CHOICE_SCARF)?;
    let e = b.check_action(Player, WATER_GUN).unwrap_err();
    assert!(e.to_string().contains("Choice item lock"));
    Ok(())
}

#[test]
fn a_switch_clears_the_move_restriction() -> Result<()> {
    let mut b = choice(item::CHOICE_SCARF)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(switch(1), SPLASH)?;
    b.check_action(Player, WATER_GUN)?;
    Ok(())
}
