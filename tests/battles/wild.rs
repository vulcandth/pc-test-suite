mod ghost;
mod restrictions;
mod roaming;
mod speed;

use pc_test_suite::prelude::*;

fn encounter() -> Result<Battle> {
    Battle::wild(
        mon(MEW, [TACKLE, SPLASH]),
        mon(MAGIKARP, [SPLASH]).level(9).hp(1),
    )
}

#[test]
fn the_game_uses_wild_battle_mode() -> Result<()> {
    let b = encounter()?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 1);
    Ok(())
}

#[test]
fn a_trainer_uses_the_other_mode() -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 2);
    Ok(())
}

#[test]
fn the_opponent_has_the_specified_level() -> Result<()> {
    let b = encounter()?;
    assert_eq!(b.opponent().level, 9);
    Ok(())
}

#[test]
fn a_knockout_ends_the_battle() -> Result<()> {
    let mut b = encounter()?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

#[test]
fn no_knockout_allows_another_turn() -> Result<()> {
    let mut b = encounter()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_faster_player_can_escape() -> Result<()> {
    let mut b = encounter()?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn run_is_unavailable_for_a_trainer_battle() -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let e = b.check_action(Player, Run).unwrap_err();
    assert!(e.to_string().contains("wild battle"));
    Ok(())
}

#[test]
fn victory_gives_no_trainer_prize() -> Result<()> {
    let mut b = encounter()?;
    let before = b.money()?;
    b.turn(TACKLE, SPLASH)?;
    b.finish()?;
    assert_eq!(b.money()?, before);
    Ok(())
}

#[test]
fn the_wild_target_cannot_switch() -> Result<()> {
    let b = encounter()?;
    let e = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(e.to_string().contains("outside"));
    Ok(())
}

#[test]
fn two_wild_opponents_are_invalid() -> Result<()> {
    let foe = mon(MAGIKARP, [SPLASH]);
    let result = Battle::builder(mon(MEW, [TACKLE]), [foe.clone(), foe])
        .wild()
        .start();
    let e = result.err().expect("two wild opponents must fail");
    assert!(e.to_string().contains("one opponent"));
    Ok(())
}

fn slow() -> Result<Battle> {
    Battle::wild(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [SPLASH]))
}

#[test]
fn a_high_roll_prevents_a_slow_escape() -> Result<()> {
    let mut b = slow()?;
    b.rolls([255]).turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_low_roll_permits_a_slow_escape() -> Result<()> {
    let mut b = slow()?;
    b.rolls([0]).turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_failed_attempt_permits_a_second_attempt() -> Result<()> {
    let mut b = slow()?;
    b.rolls([255]).turn(Run, SPLASH)?;
    b.rolls([0]).turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn escape_ends_action_selection() -> Result<()> {
    let mut b = encounter()?;
    b.turn(Run, SPLASH)?;
    assert!(b.check_action(Player, TACKLE).is_err());
    Ok(())
}

#[test]
fn the_escape_message_confirms_success() -> Result<()> {
    let mut b = slow()?;
    let t = b.rolls([0]).turn(Run, SPLASH)?;
    t.messages.assert_has("Got away safely!");
    Ok(())
}

#[test]
fn a_failed_escape_has_a_different_message() -> Result<()> {
    let mut b = slow()?;
    let t = b.rolls([255]).turn(Run, SPLASH)?;
    t.messages.assert_has("Can't escape!");
    Ok(())
}

#[test]
fn run_away_permits_escape_despite_a_faster_target() -> Result<()> {
    let mut b = Battle::wild(
        mon(EEVEE, [SPLASH]).ability(ability::RUN_AWAY),
        mon(JOLTEON, [SPLASH]),
    )?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_ghost_can_escape_despite_a_faster_target() -> Result<()> {
    let mut b = Battle::wild(mon(GASTLY, [SPLASH]), mon(JOLTEON, [SPLASH]))?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn the_run_command_is_only_for_the_player() -> Result<()> {
    let b = encounter()?;
    assert!(b.check_action(Opponent, Run).is_err());
    Ok(())
}
