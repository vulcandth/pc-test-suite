use super::*;
use item::{MENTAL_HERB, NO_ITEM};

fn same_turn(side: Side, held: Item, choice: Move, reply: Move, spent: u8, left: u8) -> Result<()> {
    let user = mon(EEVEE, [GROWL, SPLASH, WATER_GUN, DRAGON_RAGE]).item(held);
    let mut b = battle(side, user, mon(MEW, [SPLASH, DISABLE]))?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    let t = play(&mut b, side, choice, reply)?;
    assert_eq!(t.first, side.other());
    let active = t.after.active(side);
    assert_eq!(active.item, NO_ITEM);
    assert_eq!(active.disable_turns, left);
    assert_eq!(active.disabled_move, (left > 0).then_some(DRAGON_RAGE));
    assert_eq!(t.before.active(side).pp(choice) - active.pp(choice), spent);
    assert_eq!(t.hits.len(), usize::from(spent));
    let menu = b.fight_menu(side)?;
    if left > 0 {
        assert_eq!(menu.blocked, [(DRAGON_RAGE, MoveRestriction::Disabled)]);
    } else {
        assert!(menu.blocked.is_empty());
    }
    Ok(())
}

#[test]
fn player_faster_disable_prevents_the_hit_and_pp_use() -> Result<()> {
    same_turn(Player, NO_ITEM, DRAGON_RAGE, DISABLE, 0, 3)
}

#[test]
fn player_a_different_move_can_hit_on_the_turn_of_disable() -> Result<()> {
    same_turn(Player, NO_ITEM, WATER_GUN, DISABLE, 1, 3)
}

#[test]
fn player_mental_herb_allows_the_hit_and_pp_use() -> Result<()> {
    same_turn(Player, MENTAL_HERB, DRAGON_RAGE, DISABLE, 1, 0)
}

#[test]
fn player_a_repeat_without_disable_spends_pp() -> Result<()> {
    same_turn(Player, NO_ITEM, DRAGON_RAGE, SPLASH, 1, 0)
}

#[test]
fn opponent_faster_disable_prevents_the_hit_and_pp_use() -> Result<()> {
    same_turn(Opponent, NO_ITEM, DRAGON_RAGE, DISABLE, 0, 3)
}

#[test]
fn opponent_a_different_move_can_hit_on_the_turn_of_disable() -> Result<()> {
    same_turn(Opponent, NO_ITEM, WATER_GUN, DISABLE, 1, 3)
}

#[test]
fn opponent_mental_herb_allows_the_hit_and_pp_use() -> Result<()> {
    same_turn(Opponent, MENTAL_HERB, DRAGON_RAGE, DISABLE, 1, 0)
}

#[test]
fn opponent_a_repeat_without_disable_spends_pp() -> Result<()> {
    same_turn(Opponent, NO_ITEM, DRAGON_RAGE, SPLASH, 1, 0)
}

fn no_choice(side: Side, other_pp: u8, chosen: Move) -> Result<()> {
    let user = mon(MEW, [WATER_GUN, TACKLE]).pp(WATER_GUN, other_pp);
    let mut b = battle(side, user, mon(SNORLAX, [DISABLE, SPLASH]))?;
    let first = play(&mut b, side, TACKLE, DISABLE)?;
    assert_eq!(first.after.active(side).disabled_move, Some(TACKLE));
    assert_eq!(first.after.active(side).disable_turns, 4);
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(chosen)]);
    let t = play(&mut b, side, chosen, SPLASH)?;
    assert_eq!(t.hits[0].movement, chosen);
    assert_eq!(
        t.after.active(side).pp(TACKLE),
        t.before.active(side).pp(TACKLE)
    );
    assert_eq!(t.after.active(side).pp(WATER_GUN), 0);
    Ok(())
}

#[test]
fn player_only_move_with_pp_is_disabled_so_struggle_is_required() -> Result<()> {
    no_choice(Player, 0, STRUGGLE)
}

#[test]
fn player_one_pp_on_another_move_prevents_struggle() -> Result<()> {
    no_choice(Player, 1, WATER_GUN)
}

#[test]
fn opponent_only_move_with_pp_is_disabled_so_struggle_is_required() -> Result<()> {
    no_choice(Opponent, 0, STRUGGLE)
}

#[test]
fn opponent_one_pp_on_another_move_prevents_struggle() -> Result<()> {
    no_choice(Opponent, 1, WATER_GUN)
}

fn repeat(side: Side, first: Move, reply: Move, disabled: Move, count: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TACKLE, WATER_GUN]),
        mon(SNORLAX, [SPLASH, DISABLE]),
    )?;
    play(&mut b, side, TACKLE, first)?;
    let t = play(&mut b, side, WATER_GUN, reply)?;
    assert_eq!(t.after.active(side).disabled_move, Some(disabled));
    assert_eq!(t.after.active(side).disable_turns, count);
    Ok(())
}

#[test]
fn player_disable_cannot_replace_an_existing_restriction() -> Result<()> {
    repeat(Player, DISABLE, DISABLE, TACKLE, 3)
}

#[test]
fn player_disable_can_block_the_second_move_without_a_prior_restriction() -> Result<()> {
    repeat(Player, SPLASH, DISABLE, WATER_GUN, 4)
}

#[test]
fn player_a_different_move_does_not_clear_disable() -> Result<()> {
    repeat(Player, DISABLE, SPLASH, TACKLE, 3)
}

#[test]
fn opponent_disable_cannot_replace_an_existing_restriction() -> Result<()> {
    repeat(Opponent, DISABLE, DISABLE, TACKLE, 3)
}

#[test]
fn opponent_disable_can_block_the_second_move_without_a_prior_restriction() -> Result<()> {
    repeat(Opponent, SPLASH, DISABLE, WATER_GUN, 4)
}

#[test]
fn opponent_a_different_move_does_not_clear_disable() -> Result<()> {
    repeat(Opponent, DISABLE, SPLASH, TACKLE, 3)
}
