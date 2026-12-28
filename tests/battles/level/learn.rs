use super::*;

fn full() -> Result<Battle> {
    trainer(
        mon(SQUIRTLE, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
            .level(6)
            .xp_to_next(1)
            .pp(TACKLE, 1),
    )
}
fn learn_both() -> Result<Battle> {
    trainer(
        mon(BULBASAUR, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
            .level(12)
            .xp_to_next(1),
    )
}

#[test]
fn level_seven_adds_water_gun_to_the_first_empty_slot() -> Result<()> {
    let b = level_up(squirtle(6))?;
    assert_eq!(
        b.player().moves,
        [QUICK_ATTACK, WATER_GUN, NO_MOVE, NO_MOVE]
    );
    Ok(())
}

#[test]
fn level_six_has_no_water_gun() -> Result<()> {
    let b = level_up(squirtle(5))?;
    assert!(!b.player().moves.contains(&WATER_GUN));
    Ok(())
}

#[test]
fn the_new_move_has_full_pp() -> Result<()> {
    let b = level_up(squirtle(6))?;
    assert_eq!(b.player().pp(WATER_GUN), 25);
    Ok(())
}

#[test]
fn an_existing_move_does_not_gain_pp() -> Result<()> {
    let b = level_up(
        mon(SQUIRTLE, [QUICK_ATTACK, WATER_GUN])
            .level(6)
            .xp_to_next(1)
            .pp(WATER_GUN, 3),
    )?;
    assert_eq!(b.player().pp(WATER_GUN), 3);
    Ok(())
}

#[test]
fn an_existing_move_is_not_duplicated() -> Result<()> {
    let b = level_up(
        mon(SQUIRTLE, [QUICK_ATTACK, WATER_GUN])
            .level(6)
            .xp_to_next(1),
    )?;
    assert_eq!(
        b.player().moves,
        [QUICK_ATTACK, WATER_GUN, NO_MOVE, NO_MOVE]
    );
    Ok(())
}

#[test]
fn the_new_move_works_on_the_next_turn() -> Result<()> {
    let mut b = level_up(squirtle(6))?;
    b.turn(WATER_GUN, SPLASH)?;
    assert_eq!(b.player().pp(WATER_GUN), 24);
    Ok(())
}

#[test]
fn the_next_turn_rejects_an_unknown_move() -> Result<()> {
    let b = level_up(squirtle(5))?;
    assert!(b.check_action(Player, WATER_GUN).is_err());
    Ok(())
}

#[test]
fn the_announcement_identifies_the_new_move() -> Result<()> {
    let b = level_up(squirtle(6))?;
    b.messages().assert_contains("learned Water Gun!");
    Ok(())
}

#[test]
fn no_announcement_without_a_new_move() -> Result<()> {
    let b = level_up(squirtle(5))?;
    b.messages().assert_absent("learned Water Gun!");
    Ok(())
}

#[test]
fn the_player_can_replace_the_third_move() -> Result<()> {
    let mut b = full()?;
    b.replace_move(TACKLE, WATER_GUN)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().moves, [QUICK_ATTACK, LEER, WATER_GUN, SPLASH]);
    Ok(())
}

#[test]
fn decline_keeps_all_four_moves() -> Result<()> {
    let mut b = full()?;
    let t = b.decline_move(WATER_GUN).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.after.player.moves, t.before.player.moves);
    Ok(())
}

#[test]
fn the_party_keeps_the_chosen_replacement() -> Result<()> {
    let mut b = full()?;
    b.replace_move(LEER, WATER_GUN).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        b.party(Player, 1)?.moves,
        [QUICK_ATTACK, WATER_GUN, TACKLE, SPLASH]
    );
    Ok(())
}

#[test]
fn decline_preserves_the_old_pp() -> Result<()> {
    let mut b = full()?;
    b.decline_move(WATER_GUN).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.party(Player, 1)?.pp(TACKLE), 1);
    Ok(())
}

#[test]
fn replacement_starts_with_full_pp() -> Result<()> {
    let mut b = full()?;
    b.replace_move(TACKLE, WATER_GUN)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.party(Player, 1)?.pp(WATER_GUN), 25);
    Ok(())
}

#[test]
fn the_old_move_cannot_be_selected_after_replacement() -> Result<()> {
    let mut b = full()?;
    b.replace_move(TACKLE, WATER_GUN)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert!(b.check_action(Player, TACKLE).is_err());
    Ok(())
}

#[test]
fn decline_keeps_the_old_move_available() -> Result<()> {
    let mut b = full()?;
    b.decline_move(WATER_GUN).turn(QUICK_ATTACK, SPLASH)?;
    b.check_action(Player, TACKLE)?;
    Ok(())
}

#[test]
fn two_offers_allow_two_different_replacements() -> Result<()> {
    let mut b = learn_both()?;
    b.replace_move(TACKLE, POISONPOWDER)
        .replace_move(SPLASH, SLEEP_POWDER)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        b.player().moves,
        [QUICK_ATTACK, LEER, POISONPOWDER, SLEEP_POWDER]
    );
    Ok(())
}

#[test]
fn declining_the_first_still_allows_the_second() -> Result<()> {
    let mut b = learn_both()?;
    b.decline_move(POISONPOWDER)
        .replace_move(LEER, SLEEP_POWDER)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        b.player().moves,
        [QUICK_ATTACK, SLEEP_POWDER, TACKLE, SPLASH]
    );
    Ok(())
}

#[test]
fn declining_the_second_keeps_the_first() -> Result<()> {
    let mut b = learn_both()?;
    b.replace_move(SPLASH, POISONPOWDER)
        .decline_move(SLEEP_POWDER)
        .turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().moves, [QUICK_ATTACK, LEER, TACKLE, POISONPOWDER]);
    Ok(())
}
