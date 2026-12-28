use pc_test_suite::prelude::*;

#[test]
fn tackle_damages_the_target() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))?;
    let start = b.opponent().hp;
    b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < start);
    Ok(())
}

#[test]
fn player_spends_pp_from_selected_slot() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE, GROWL, SPLASH, LEER]),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(LEER);
    b.turn(LEER, SPLASH)?;
    assert_eq!(b.player().pp(LEER), before - 1);
    Ok(())
}

#[test]
fn opponent_spends_pp_from_selected_slot() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [GROWL, TACKLE]))?;
    let before = b.opponent().pp(TACKLE);
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.opponent().pp(TACKLE), before - 1);
    Ok(())
}

#[test]
fn unselected_move_keeps_its_pp() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let before = b.player().pp(GROWL);
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().pp(GROWL), before);
    Ok(())
}

#[test]
fn second_turn_uses_new_opponent_decision() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH, GROWL]))?;
    b.turn(SPLASH, SPLASH)?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn higher_speed_wins_equal_priority() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]), mon(PIKACHU, [SPLASH]))?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Opponent);
    Ok(())
}

#[test]
fn quick_attack_beats_higher_speed() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [QUICK_ATTACK]), mon(PIKACHU, [SPLASH]))?;
    assert_eq!(b.turn(QUICK_ATTACK, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn trick_room_reverses_speed_order() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [TRICK_ROOM, SPLASH]), mon(PIKACHU, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn last_opponent_faint_ends_battle() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [QUICK_ATTACK]), mon(MAGIKARP, [SPLASH]).hp(1))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

#[test]
fn last_player_faint_ends_battle() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]).hp(1), mon(EEVEE, [QUICK_ATTACK]))?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.state().outcome, Outcome::Lost);
    Ok(())
}
