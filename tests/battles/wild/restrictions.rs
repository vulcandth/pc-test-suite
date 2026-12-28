use super::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH, ROAR, TELEPORT]).level(60)
}
fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(30)
}
fn special(kind: WildKind) -> Result<Battle> {
    Battle::builder(lead(), target())
        .wild_kind(kind)
        .bag([(item::MASTER_BALL, 1)])
        .start()
}

#[test]
fn a_trap_blocks_the_run_command() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages.assert_has("Can't escape!");
    Ok(())
}

#[test]
fn a_legendary_encounter_blocks_the_run_command() -> Result<()> {
    let mut b = special(WildKind::Legendary)?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages.assert_has("Can't escape!");
    Ok(())
}

#[test]
fn the_same_team_can_leave_a_regular_encounter() -> Result<()> {
    let mut b = Battle::wild(lead(), target())?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_trap_prevents_teleport() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.turn(TELEPORT, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_legendary_encounter_prevents_teleport() -> Result<()> {
    let mut b = special(WildKind::Legendary)?;
    let t = b.turn(TELEPORT, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_trap_prevents_roar() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_legendary_encounter_prevents_roar() -> Result<()> {
    let mut b = special(WildKind::Legendary)?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_trap_permits_capture() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_legendary_encounter_permits_capture() -> Result<()> {
    let mut b = special(WildKind::Legendary)?;
    let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_wild_teleport_removes_the_opponent() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(ABRA, [TELEPORT]))?;
    let t = b.turn(SPLASH, TELEPORT)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    Ok(())
}

#[test]
fn a_wild_roar_removes_the_player_at_equal_levels() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(ENTEI, [ROAR]).level(60))?;
    let t = b.turn(SPLASH, ROAR)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_lower_level_wild_user_cannot_end_the_battle_with_roar() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(ENTEI, [ROAR]).level(59))?;
    let t = b.turn(SPLASH, ROAR)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_lower_level_player_cannot_end_the_battle_with_roar() -> Result<()> {
    let mut b = Battle::wild(lead(), target().level(61))?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_player_at_the_same_level_can_make_the_target_flee() -> Result<()> {
    let mut b = Battle::wild(lead(), target().level(60))?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    Ok(())
}
