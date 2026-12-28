//! Auto leaves each decision to the game. An explicit action still overrides the trainer.
mod choices;
mod medicine;
mod reserves;
mod status;

use pc_test_suite::prelude::*;

fn player() -> Mon {
    mon(MEW, [SPLASH])
}

fn decision(b: &mut Battle, expected: impl Into<Action>) -> Result<()> {
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(expected.into()));
    Ok(())
}

#[test]
fn only_the_opponent_can_use_auto() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    assert!(b.check_action(Player, Auto).is_err());
    Ok(())
}

#[test]
fn a_trainer_can_use_auto() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    b.check_action(Opponent, Auto)?;
    Ok(())
}

#[test]
fn the_default_class_is_youngster() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    assert_eq!(b.emulator().byte("wTrainerClass")?, trainer::YOUNGSTER.id());
    Ok(())
}

#[test]
fn the_selected_class_replaces_youngster() -> Result<()> {
    let b = Battle::builder(player(), mon(EEVEE, [TACKLE]))
        .trainer(trainer::FALKNER)
        .start()?;
    assert_eq!(b.emulator().byte("wTrainerClass")?, trainer::FALKNER.id());
    Ok(())
}

#[test]
fn a_selected_move_still_overrides_a_trainer_decision() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH, TACKLE]).hp(1))
        .trainer(trainer::FALKNER)
        .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn an_early_escape_has_no_combat_decision() -> Result<()> {
    let mut b = Battle::wild(player(), mon(EEVEE, [TACKLE]))?;
    let t = b.turn(Run, Auto)?;
    assert_eq!(t.opponent_action, None);
    Ok(())
}
