use super::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH, MEAN_LOOK, DRAGON_RAGE]).level(60)
}
fn target() -> Mon {
    mon(RAIKOU, [SPLASH]).level(40)
}
fn start(opponent: Mon) -> Result<Battle> {
    Battle::builder(lead(), opponent)
        .wild_kind(WildKind::Roaming)
        .bag([(item::MASTER_BALL, 1)])
        .start()
}

#[test]
fn a_roamer_can_choose_run_instead_of_its_move() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(Run));
    Ok(())
}

#[test]
fn a_regular_wild_target_chooses_its_move() -> Result<()> {
    let mut b = Battle::wild(lead(), target())?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn an_unrestrained_roamer_flees() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    Ok(())
}

#[test]
fn the_flee_message_names_the_roamer() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(SPLASH, SPLASH)?;
    t.messages.assert_has("Raikou fled!");
    Ok(())
}

#[test]
fn a_roamer_cannot_flee_while_asleep() -> Result<()> {
    let mut b = start(target().status(Status::Sleep(3)))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_frozen_roamer_cannot_choose_run() -> Result<()> {
    let mut b = start(target().status(Status::Freeze))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn poison_does_not_prevent_escape() -> Result<()> {
    let mut b = start(target().status(Status::Poison))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    Ok(())
}

#[test]
fn mean_look_blocks_the_pending_escape() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(MEAN_LOOK, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn mean_look_reports_the_failed_escape() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(MEAN_LOOK, SPLASH)?;
    t.messages.assert_has("Foe Raikou can't escape!");
    Ok(())
}

#[test]
fn a_trapped_roamer_selects_a_move_on_the_next_turn() -> Result<()> {
    let mut b = start(target())?;
    b.turn(MEAN_LOOK, Auto)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn shadow_tag_prevents_the_escape_choice() -> Result<()> {
    let mut b = Battle::builder(
        mon(WOBBUFFET, [SPLASH]).ability(ability::SHADOW_TAG),
        target(),
    )
    .wild_kind(WildKind::Roaming)
    .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn a_ghost_type_ignores_shadow_tag() -> Result<()> {
    let mut b = Battle::builder(
        mon(WOBBUFFET, [SPLASH]).ability(ability::SHADOW_TAG),
        mon(GASTLY, [SPLASH]),
    )
    .wild_kind(WildKind::Roaming)
    .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.opponent_action, Some(Run));
    Ok(())
}

#[test]
fn a_slow_player_can_leave_if_the_roamer_also_tries_to_leave() -> Result<()> {
    let mut b = Battle::builder(mon(SLOWPOKE, [SPLASH]).level(5), target())
        .wild_kind(WildKind::Roaming)
        .start()?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn sleep_restores_the_speed_check_for_the_player() -> Result<()> {
    let mut b = Battle::builder(
        mon(SLOWPOKE, [SPLASH]).level(5),
        target().status(Status::Sleep(3)),
    )
    .wild_kind(WildKind::Roaming)
    .start()?;
    let t = b.rolls([255]).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn the_record_keeps_damage_after_escape() -> Result<()> {
    let mut b = start(target())?;
    let initial = b.roamer()?.unwrap().hp;
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().hp, initial - 40);
    Ok(())
}

#[test]
fn the_record_keeps_full_hp_without_damage() -> Result<()> {
    let mut b = start(target())?;
    let initial = b.roamer()?.unwrap().hp;
    b.turn(SPLASH, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().hp, initial);
    Ok(())
}

#[test]
fn the_record_keeps_a_burn() -> Result<()> {
    let mut b = start(target().status(Status::Burn))?;
    b.turn(SPLASH, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().status, Status::Burn);
    Ok(())
}

#[test]
fn the_record_converts_bad_poison_to_regular_poison() -> Result<()> {
    let mut b = start(target().status(Status::Toxic))?;
    b.turn(SPLASH, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().status, Status::Poison);
    Ok(())
}

#[test]
fn a_healthy_roamer_stays_healthy() -> Result<()> {
    let mut b = start(target())?;
    b.turn(SPLASH, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().status, Status::Healthy);
    Ok(())
}

#[test]
fn a_knockout_clears_the_record() -> Result<()> {
    let mut b = start(target().hp(40))?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?, None);
    Ok(())
}

#[test]
fn one_hp_preserves_the_record() -> Result<()> {
    let mut b = start(target().hp(41))?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().hp, 1);
    Ok(())
}

#[test]
fn a_capture_clears_the_record() -> Result<()> {
    let mut b = start(target())?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?, None);
    Ok(())
}

#[test]
fn a_player_escape_preserves_the_record() -> Result<()> {
    let mut b = start(target())?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.roamer()?.unwrap().species, RAIKOU);
    Ok(())
}
