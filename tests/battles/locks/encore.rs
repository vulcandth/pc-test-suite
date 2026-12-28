use super::*;
use item::{MENTAL_HERB, NO_ITEM};

// The target chose Tackle. A faster Encore can replace it with Dragon Rage.
fn fast(side: Side, held: Item, reply: Move) -> Result<(Battle, Turn)> {
    let user = mon(EEVEE, [TACKLE, GROWL, SPLASH, DRAGON_RAGE]).item(held);
    let mut b = battle(side, user, mon(MEW, [SPLASH, ENCORE]))?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    let t = play(&mut b, side, TACKLE, reply)?;
    assert_eq!(t.first, side.other());
    Ok((b, t))
}

fn attack(side: Side, held: Item, reply: Move, expected: Move) -> Result<()> {
    let (_b, t) = fast(side, held, reply)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, expected);
    assert_eq!(t.after.active(side).item, NO_ITEM);
    Ok(())
}

fn points(side: Side, held: Item, reply: Move, movement: Move, amount: u8) -> Result<()> {
    let (b, t) = fast(side, held, reply)?;
    let expected = t.before.active(side).pp(movement) - amount;
    assert_eq!(t.after.active(side).pp(movement), expected);
    assert_eq!(b.party(side, 1)?.pp(movement), expected);
    Ok(())
}

fn remaining(side: Side, held: Item, count: u8) -> Result<()> {
    let (b, t) = fast(side, held, ENCORE)?;
    let user = t.after.active(side);
    assert_eq!(user.encore_turns, count);
    let menu = b.fight_menu(side)?;
    if count == 0 {
        assert_eq!(user.encored_move, None);
        assert_eq!(menu.actions.len(), 4);
        assert!(menu.blocked.is_empty());
    } else {
        assert_eq!(user.encored_move, Some(DRAGON_RAGE));
        assert_eq!(menu.actions, [Action::Move(DRAGON_RAGE)]);
        assert_eq!(
            menu.blocked,
            [
                (TACKLE, MoveRestriction::Encore),
                (GROWL, MoveRestriction::Encore),
                (SPLASH, MoveRestriction::Encore)
            ]
        );
    }
    Ok(())
}

#[test]
fn player_is_forced_to_repeat_dragon_rage() -> Result<()> {
    attack(Player, NO_ITEM, ENCORE, DRAGON_RAGE)
}

#[test]
fn player_uses_tackle_without_encore() -> Result<()> {
    attack(Player, NO_ITEM, SPLASH, TACKLE)
}

#[test]
fn player_uses_tackle_after_mental_herb() -> Result<()> {
    attack(Player, MENTAL_HERB, ENCORE, TACKLE)
}

#[test]
fn player_pays_for_the_forced_move() -> Result<()> {
    points(Player, NO_ITEM, ENCORE, DRAGON_RAGE, 1)
}

#[test]
fn player_keeps_the_pp_of_the_replaced_selection() -> Result<()> {
    points(Player, NO_ITEM, ENCORE, TACKLE, 0)
}

#[test]
fn player_pays_for_tackle_without_encore() -> Result<()> {
    points(Player, NO_ITEM, SPLASH, TACKLE, 1)
}

#[test]
fn player_keeps_dragon_rage_pp_without_encore() -> Result<()> {
    points(Player, NO_ITEM, SPLASH, DRAGON_RAGE, 0)
}

#[test]
fn player_pays_for_tackle_after_mental_herb() -> Result<()> {
    points(Player, MENTAL_HERB, ENCORE, TACKLE, 1)
}

#[test]
fn player_keeps_dragon_rage_pp_after_mental_herb() -> Result<()> {
    points(Player, MENTAL_HERB, ENCORE, DRAGON_RAGE, 0)
}

#[test]
fn player_has_two_turns_left_after_a_faster_encore() -> Result<()> {
    remaining(Player, NO_ITEM, 2)
}

#[test]
fn player_has_no_turns_left_after_mental_herb() -> Result<()> {
    remaining(Player, MENTAL_HERB, 0)
}

#[test]
fn opponent_is_forced_to_repeat_dragon_rage() -> Result<()> {
    attack(Opponent, NO_ITEM, ENCORE, DRAGON_RAGE)
}

#[test]
fn opponent_uses_tackle_without_encore() -> Result<()> {
    attack(Opponent, NO_ITEM, SPLASH, TACKLE)
}

#[test]
fn opponent_uses_tackle_after_mental_herb() -> Result<()> {
    attack(Opponent, MENTAL_HERB, ENCORE, TACKLE)
}

#[test]
fn opponent_pays_for_the_forced_move() -> Result<()> {
    points(Opponent, NO_ITEM, ENCORE, DRAGON_RAGE, 1)
}

#[test]
fn opponent_keeps_the_pp_of_the_replaced_selection() -> Result<()> {
    points(Opponent, NO_ITEM, ENCORE, TACKLE, 0)
}

#[test]
fn opponent_pays_for_tackle_without_encore() -> Result<()> {
    points(Opponent, NO_ITEM, SPLASH, TACKLE, 1)
}

#[test]
fn opponent_keeps_dragon_rage_pp_without_encore() -> Result<()> {
    points(Opponent, NO_ITEM, SPLASH, DRAGON_RAGE, 0)
}

#[test]
fn opponent_pays_for_tackle_after_mental_herb() -> Result<()> {
    points(Opponent, MENTAL_HERB, ENCORE, TACKLE, 1)
}

#[test]
fn opponent_keeps_dragon_rage_pp_after_mental_herb() -> Result<()> {
    points(Opponent, MENTAL_HERB, ENCORE, DRAGON_RAGE, 0)
}

#[test]
fn opponent_has_two_turns_left_after_a_faster_encore() -> Result<()> {
    remaining(Opponent, NO_ITEM, 2)
}

#[test]
fn opponent_has_no_turns_left_after_mental_herb() -> Result<()> {
    remaining(Opponent, MENTAL_HERB, 0)
}

fn empty(side: Side, pp: u8, remaining: u8) -> Result<()> {
    let user = mon(MEW, [TACKLE, SPLASH]).pp(SPLASH, pp);
    let mut b = battle(side, user, mon(SNORLAX, [ENCORE, SPLASH]))?;
    let first = play(&mut b, side, SPLASH, ENCORE)?;
    assert_eq!(first.after.active(side).encore_turns, 3);
    assert_eq!(first.after.active(side).encored_move, Some(SPLASH));
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.pp(SPLASH), pp - 2);
    assert_eq!(active.encore_turns, remaining);
    assert_eq!(b.check_action(side, TACKLE).is_ok(), remaining == 0);
    assert!(b.check_action(side, STRUGGLE).is_err());
    Ok(())
}

#[test]
fn player_using_the_last_pp_ends_encore() -> Result<()> {
    empty(Player, 2, 0)
}

#[test]
fn player_one_pp_left_keeps_encore() -> Result<()> {
    empty(Player, 3, 2)
}

#[test]
fn opponent_using_the_last_pp_ends_encore() -> Result<()> {
    empty(Opponent, 2, 0)
}

#[test]
fn opponent_one_pp_left_keeps_encore() -> Result<()> {
    empty(Opponent, 3, 2)
}
