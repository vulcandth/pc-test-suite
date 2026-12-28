use super::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH, DRAGON_RAGE])
}
fn foe() -> Mon {
    mon(GASTLY, [DRAGON_RAGE]).level(20)
}
fn ghost() -> Result<Battle> {
    Battle::builder(lead(), foe())
        .wild_kind(WildKind::Ghost)
        .bag([(item::MASTER_BALL, 1)])
        .start()
}

#[test]
fn an_unidentified_ghost_has_no_seen_entry() -> Result<()> {
    let b = ghost()?;
    assert!(!b.pokedex(GASTLY)?.seen);
    Ok(())
}

#[test]
fn an_identified_gastly_has_a_seen_entry() -> Result<()> {
    let b = Battle::wild(lead(), foe())?;
    assert!(b.pokedex(GASTLY)?.seen);
    Ok(())
}

#[test]
fn fight_displays_the_fear_message() -> Result<()> {
    let mut b = ghost()?;
    let t = b.turn(Fight, DRAGON_RAGE)?;
    t.messages.assert_has("Mew is too scared to move!");
    Ok(())
}

#[test]
fn ordinary_fight_does_not_show_fear() -> Result<()> {
    let mut b = Battle::wild(lead(), foe())?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent("scared");
    Ok(())
}

#[test]
fn the_ghost_displays_its_warning() -> Result<()> {
    let mut b = ghost()?;
    let t = b.turn(Fight, DRAGON_RAGE)?;
    t.messages.assert_has("Ghost: Get out… Get out…");
    Ok(())
}

#[test]
fn the_warning_replaces_the_attack() -> Result<()> {
    let mut b = ghost()?;
    let t = b.turn(Fight, DRAGON_RAGE)?;
    assert_eq!(t.after.player.hp, t.before.player.hp);
    Ok(())
}

#[test]
fn an_identified_gastly_can_attack() -> Result<()> {
    let mut b = Battle::wild(lead(), foe())?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn the_ghost_uses_no_pp() -> Result<()> {
    let mut b = ghost()?;
    let t = b.turn(Fight, DRAGON_RAGE)?;
    assert_eq!(
        t.before.opponent.pp(DRAGON_RAGE),
        t.after.opponent.pp(DRAGON_RAGE)
    );
    Ok(())
}

#[test]
fn an_identified_gastly_uses_one_pp() -> Result<()> {
    let mut b = Battle::wild(lead(), foe())?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(
        t.before.opponent.pp(DRAGON_RAGE) - t.after.opponent.pp(DRAGON_RAGE),
        1
    );
    Ok(())
}

#[test]
fn the_player_cannot_select_a_move_against_the_ghost() -> Result<()> {
    let b = ghost()?;
    assert!(b.check_action(Player, SPLASH).is_err());
    Ok(())
}

#[test]
fn the_player_must_select_a_move_against_an_identified_target() -> Result<()> {
    let b = Battle::wild(lead(), foe())?;
    assert!(b.check_action(Player, Fight).is_err());
    Ok(())
}

#[test]
fn the_ghost_blocks_even_a_master_ball() -> Result<()> {
    let mut b = ghost()?;
    let t = b
        .expect_refusal(use_item(item::MASTER_BALL))
        .turn(Fight, DRAGON_RAGE)?;
    t.messages.assert_has("The Pokémon can't be caught!");
    Ok(())
}

#[test]
fn the_refusal_does_not_use_the_ball() -> Result<()> {
    let mut b = ghost()?;
    b.expect_refusal(use_item(item::MASTER_BALL))
        .turn(Run, DRAGON_RAGE)?;
    assert_eq!(b.quantity(item::MASTER_BALL)?, 1);
    Ok(())
}

#[test]
fn a_master_ball_catches_an_identified_gastly() -> Result<()> {
    let mut b = Battle::builder(lead(), foe())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    let t = b.turn(use_item(item::MASTER_BALL), DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_slow_player_can_leave_the_ghost_battle() -> Result<()> {
    let mut b = Battle::builder(mon(SLOWPOKE, [SPLASH]).level(20), foe())
        .wild_kind(WildKind::Ghost)
        .start()?;
    let t = b.turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn an_identified_target_can_prevent_escape() -> Result<()> {
    let mut b = Battle::wild(mon(SLOWPOKE, [SPLASH]).level(20), foe())?;
    let t = b.rolls([255]).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}
