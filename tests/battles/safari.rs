mod escape;
mod throws;
mod timers;

use SafariAction::{Bait, Ball, Rock};
use pc_test_suite::prelude::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH])
}
fn target() -> Mon {
    mon(SCYTHER, [SPLASH]).level(14)
}

fn safari(balls: u8) -> Result<SafariBattle> {
    Battle::builder(lead(), target()).safari(balls)
}

#[test]
fn the_player_has_no_active_member() -> Result<()> {
    let b = safari(30)?;
    assert_eq!(b.emulator().byte("wBattleMonSpecies")?, 0);
    Ok(())
}

#[test]
fn a_standard_wild_battle_sends_the_first_member() -> Result<()> {
    let b = Battle::wild(lead(), target())?;
    assert_eq!(b.player().species, MEW);
    Ok(())
}

#[test]
fn the_player_can_start_with_thirty_balls() -> Result<()> {
    let b = safari(30)?;
    assert_eq!(b.state().balls, 30);
    Ok(())
}

#[test]
fn an_extra_safari_ball_is_invalid() -> Result<()> {
    let e = safari(31).err().unwrap();
    assert!(e.to_string().contains("1 to 30"));
    Ok(())
}

#[test]
fn a_safari_encounter_needs_a_ball() -> Result<()> {
    let e = safari(0).err().unwrap();
    assert!(e.to_string().contains("1 to 30"));
    Ok(())
}

#[test]
fn run_consumes_no_balls() -> Result<()> {
    let mut b = safari(1)?;
    let t = b.turn(SafariAction::Run)?;
    assert_eq!(t.after.balls, 1);
    Ok(())
}

#[test]
fn run_leaves_the_party_intact() -> Result<()> {
    let mut b = safari(30)?;
    let original = b.party(Player, 1)?;
    b.turn(SafariAction::Run)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?, original);
    Ok(())
}

#[test]
fn a_run_leaves_no_caught_record() -> Result<()> {
    let mut b = safari(30)?;
    b.turn(SafariAction::Run)?;
    assert!(!b.pokedex(SCYTHER)?.caught);
    Ok(())
}

#[test]
fn the_player_can_leave_even_with_a_slow_lead() -> Result<()> {
    let mut b = Battle::builder(mon(SLOWPOKE, [SPLASH]).level(5), target()).safari(30)?;
    let t = b.turn(SafariAction::Run)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn the_player_cannot_act_after_escape() -> Result<()> {
    let mut b = safari(30)?;
    b.turn(SafariAction::Run)?;
    assert!(b.turn(Ball).is_err());
    Ok(())
}

#[test]
fn the_player_can_act_after_a_failed_throw() -> Result<()> {
    let mut b = safari(30)?;
    b.shake_rolls([255]).rolls([255]).turn(Ball)?;
    let t = b.turn(SafariAction::Run)?;
    assert_eq!(t.number, 2);
    Ok(())
}
