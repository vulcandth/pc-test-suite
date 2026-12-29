use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(PRIMEAPE, [TACKLE, SPLASH]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    Ok(b)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn cannot_select_a_different_move() -> Result<()> {
    let b = battle(ability::GORILLA_TACTICS)?;
    assert_eq!(b.fight_menu(Player)?.actions, [Action::Move(TACKLE)]);
    let err = b.check_action(Player, SPLASH).unwrap_err();
    assert!(err.to_string().contains("Gorilla Tactics"));
    Ok(())
}

#[test]
fn the_first_move_remains_available() -> Result<()> {
    let b = battle(ability::GORILLA_TACTICS)?;
    b.check_action(Player, TACKLE)?;
    Ok(())
}

#[test]
fn a_different_move_is_available_without_the_ability() -> Result<()> {
    let b = battle(ability::ANGER_POINT)?;
    b.check_action(Player, SPLASH)?;
    Ok(())
}
