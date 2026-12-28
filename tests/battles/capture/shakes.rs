use super::*;

fn attempt(rolls: &[u8]) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 2)])
        .start()?;
    let t = b
        .shake_rolls(rolls.iter().copied())
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    Ok((b, t))
}

fn escape(rolls: &[u8], message: &str) -> Result<()> {
    let (_b, t) = attempt(rolls)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), rolls.len());
    t.messages.assert_contains(message);
    t.messages.assert_absent("was caught!");
    Ok(())
}

#[test]
fn no_shake_before_escape() -> Result<()> {
    escape(&[255], "broke free!")
}

#[test]
fn one_shake_before_escape() -> Result<()> {
    escape(&[0, 255], "It appeared to be caught!")
}

#[test]
fn two_shakes_before_escape() -> Result<()> {
    escape(&[0, 0, 255], "Almost had it!")
}

#[test]
fn three_shakes_before_escape() -> Result<()> {
    escape(&[0, 0, 0, 255], "It was so close too!")
}

// Full HP gives a rate of 85. The shake limit is floor(256 * (85 / 255) ^ (3 / 16)).
#[test]
fn the_value_below_the_limit_passes_all_four_checks() -> Result<()> {
    let (_b, t) = attempt(&[207; 4])?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), 4);
    Ok(())
}

#[test]
fn the_limit_fails_the_first_check() -> Result<()> {
    let (_b, t) = attempt(&[208])?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(t.capture.expect("throw").shake_limit, Some(208));
    Ok(())
}

#[test]
fn a_catch_names_the_target() -> Result<()> {
    let (_b, t) = attempt(&[0; 4])?;
    t.messages.assert_contains("Magikarp was caught!");
    t.messages.assert_absent("broke free!");
    Ok(())
}

#[test]
fn the_last_bad_check_keeps_the_party_size() -> Result<()> {
    let (b, _) = attempt(&[0, 0, 0, 255])?;
    assert_eq!(b.emulator().byte("wPartyCount")?, 1);
    Ok(())
}

#[test]
fn the_last_good_check_adds_one_member() -> Result<()> {
    let (b, _) = attempt(&[0; 4])?;
    assert_eq!(b.emulator().byte("wPartyCount")?, 2);
    Ok(())
}

#[test]
fn the_opponent_moves_after_an_escape() -> Result<()> {
    let (_b, t) = attempt(&[255])?;
    assert_eq!(
        t.after.opponent.pp(SPLASH),
        t.before.opponent.pp(SPLASH) - 1
    );
    Ok(())
}

#[test]
fn the_opponent_cannot_move_after_a_catch() -> Result<()> {
    let (_b, t) = attempt(&[0; 4])?;
    assert_eq!(t.after.opponent.pp(SPLASH), t.before.opponent.pp(SPLASH));
    Ok(())
}

#[test]
fn escape_uses_only_one_ball() -> Result<()> {
    let (b, _) = attempt(&[255])?;
    assert_eq!(b.quantity(item::POKE_BALL)?, 1);
    Ok(())
}

#[test]
fn a_catch_uses_only_one_ball() -> Result<()> {
    let (b, _) = attempt(&[0; 4])?;
    assert_eq!(b.quantity(item::POKE_BALL)?, 1);
    Ok(())
}

#[test]
fn the_next_throw_starts_with_a_new_count() -> Result<()> {
    let (mut b, _) = attempt(&[0, 0, 0, 255])?;
    let t = b
        .shake_rolls([0; 4])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(t.capture.expect("second throw").shake_rolls.len(), 4);
    Ok(())
}

#[test]
fn three_good_checks_do_not_change_the_next_throw() -> Result<()> {
    let (mut b, _) = attempt(&[0, 0, 0, 255])?;
    let t = b
        .shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.capture.expect("second throw").shake_rolls.len(), 1);
    t.messages.assert_contains("broke free!");
    Ok(())
}

#[test]
fn the_master_ball_skips_all_shake_checks() -> Result<()> {
    let mut b = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(t.capture.expect("throw").shake_rolls.len(), 0);
    Ok(())
}

#[test]
fn a_trainer_block_prevents_the_checks() -> Result<()> {
    let mut b = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]))
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    let t = b.turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.capture, None);
    t.messages.assert_contains("blocked the Ball!");
    Ok(())
}

#[test]
fn a_wild_target_does_not_block_the_throw() -> Result<()> {
    let (_b, t) = attempt(&[255])?;
    assert!(t.capture.is_some());
    t.messages.assert_absent("blocked the Ball!");
    Ok(())
}

#[test]
fn the_record_keeps_the_failed_check() -> Result<()> {
    let (_b, t) = attempt(&[6, 100, 212])?;
    assert_eq!(t.capture.expect("throw").shake_rolls, [6, 100, 212]);
    Ok(())
}

#[test]
fn the_record_has_no_extra_check_after_a_catch() -> Result<()> {
    let (_b, t) = attempt(&[6, 100, 50, 18])?;
    assert_eq!(t.capture.expect("throw").shake_rolls, [6, 100, 50, 18]);
    Ok(())
}

#[test]
fn the_natural_rolls_can_reproduce_the_result() -> Result<()> {
    let (_original, t) = attempt(&[])?;
    let rolls = t.capture.expect("natural capture");
    assert!(!rolls.shake_rolls.is_empty());
    let mut b = Battle::builder(lead(), mon(MAGIKARP, [SPLASH]))
        .wild()
        .seed(1234)
        .bag([(item::POKE_BALL, 2)])
        .start()?;
    let replay = b
        .critical_capture_roll(rolls.critical_roll)
        .shake_rolls(rolls.shake_rolls.iter().copied())
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(replay.capture, Some(rolls));
    assert_eq!(replay.after.outcome, t.after.outcome);
    Ok(())
}

#[test]
fn a_changed_final_roll_changes_the_result() -> Result<()> {
    let (_first, t) = attempt(&[0, 1, 2, 207])?;
    let (_second, changed) = attempt(&[0, 1, 2, 208])?;
    assert_ne!(t.after.outcome, changed.after.outcome);
    Ok(())
}
