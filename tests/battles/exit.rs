//! The game selects the result before the map script applies the last effects.
mod escape;
mod forfeit;
mod restoration;
mod rewards;

use pc_test_suite::prelude::*;

fn lead() -> Mon {
    mon(MEW, [QUICK_ATTACK, SPLASH])
}

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}

fn wild(user: Mon) -> Result<Battle> {
    Battle::builder(user, target())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()
}

#[test]
fn cannot_finish_a_battle_in_progress() -> Result<()> {
    let mut b = wild(lead())?;
    assert!(b.finish().is_err());
    Ok(())
}

#[test]
fn a_rejected_exit_still_allows_a_turn() -> Result<()> {
    let mut b = wild(lead())?;
    assert!(b.finish().is_err());
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 0);
    Ok(())
}

#[test]
fn cannot_repeat_a_victory() -> Result<()> {
    let mut b = wild(lead())?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    assert!(b.finish().is_err());
    Ok(())
}

#[test]
fn a_defeat_closes_battle_mode() -> Result<()> {
    let mut b = Battle::new(lead().hp(1), mon(EEVEE, [QUICK_ATTACK]))?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    b.finish()?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 0);
    Ok(())
}

#[test]
fn a_wild_defeat_keeps_the_faint() -> Result<()> {
    let mut b = Battle::wild(lead().hp(1), mon(EEVEE, [QUICK_ATTACK]))?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    b.finish()?;
    assert!(b.party(Player, 1)?.fainted());
    Ok(())
}

#[test]
fn a_capture_keeps_the_new_member() -> Result<()> {
    let mut b = wild(lead())?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 2)?.species, MAGIKARP);
    Ok(())
}

#[test]
fn escape_does_not_add_a_member() -> Result<()> {
    let mut b = wild(lead())?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert!(b.party(Player, 2).is_err());
    Ok(())
}

#[test]
fn an_escape_clears_the_attempt_counter() -> Result<()> {
    let mut b = wild(lead())?;
    b.turn(Run, SPLASH)?;
    assert_ne!(b.emulator().byte("wNumFleeAttempts")?, 0);
    b.finish()?;
    assert_eq!(b.emulator().byte("wNumFleeAttempts")?, 0);
    Ok(())
}

#[test]
fn toxic_becomes_regular_poison_after_a_win() -> Result<()> {
    let mut b = wild(lead().status(Status::Toxic))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.status, Status::Poison);
    Ok(())
}

#[test]
fn toxic_becomes_regular_poison_after_escape() -> Result<()> {
    let mut b = wild(lead().status(Status::Toxic))?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.status, Status::Poison);
    Ok(())
}

#[test]
fn a_burn_stays_after_a_win() -> Result<()> {
    let mut b = wild(lead().status(Status::Burn))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.status, Status::Burn);
    Ok(())
}

#[test]
fn the_last_snapshot_keeps_toxic() -> Result<()> {
    let mut b = wild(lead().status(Status::Toxic))?;
    let t = b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(t.after.player.status, Status::Toxic);
    Ok(())
}
