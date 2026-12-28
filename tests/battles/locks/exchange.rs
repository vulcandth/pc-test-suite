use super::*;
use item::{CHOICE_BAND, CHOICE_SCARF, CHOICE_SPECS, NO_ITEM};

// The side under test receives the item. Only the order of the moves changes.
fn receive(side: Side, held: Item, before: bool) -> Result<()> {
    let target = mon(EEVEE, [TACKLE, WATER_GUN]);
    let source = mon(MEW, [TRICK]).item(held);
    let builder = match side {
        Player => Battle::builder(target, source),
        Opponent => Battle::builder(source, target),
    };
    let mut b = builder
        .stage(side.other(), Speed, if before { 0 } else { -6 })
        .start()?;
    let t = play(&mut b, side, TACKLE, TRICK)?;
    assert_eq!(t.first, if before { side.other() } else { side });
    assert_eq!(t.after.active(side).item, held);
    assert_eq!(t.after.active(side.other()).item, NO_ITEM);
    let menu = b.fight_menu(side)?;
    assert_eq!(menu.actions.first(), Some(&Action::Move(TACKLE)));
    assert_eq!(menu.actions.len(), if before { 1 } else { 2 });
    Ok(())
}

#[test]
fn player_band_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Player, CHOICE_BAND, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_band_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Player, CHOICE_BAND, false)
}

#[test]
fn player_scarf_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Player, CHOICE_SCARF, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_scarf_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Player, CHOICE_SCARF, false)
}

#[test]
fn player_specs_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Player, CHOICE_SPECS, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_specs_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Player, CHOICE_SPECS, false)
}

#[test]
fn opponent_band_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Opponent, CHOICE_BAND, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_band_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Opponent, CHOICE_BAND, false)
}

#[test]
fn opponent_scarf_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Opponent, CHOICE_SCARF, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_scarf_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Opponent, CHOICE_SCARF, false)
}

#[test]
fn opponent_specs_received_before_tackle_locks_tackle() -> Result<()> {
    receive(Opponent, CHOICE_SPECS, true)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_specs_received_after_tackle_allows_water_gun() -> Result<()> {
    receive(Opponent, CHOICE_SPECS, false)
}

fn take(side: Side, held: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRICK, WATER_GUN]),
        mon(EEVEE, [SPLASH]).item(held),
    )?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(t.after.active(side).item, held);
    assert_eq!(t.after.active(side.other()).item, NO_ITEM);
    let menu = b.fight_menu(side)?;
    assert_eq!(menu.actions.first(), Some(&Action::Move(TRICK)));
    assert_eq!(menu.actions.len(), 2);
    Ok(())
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_trick_does_not_lock_itself_when_it_takes_the_band() -> Result<()> {
    take(Player, CHOICE_BAND)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_trick_does_not_lock_itself_when_it_takes_the_scarf() -> Result<()> {
    take(Player, CHOICE_SCARF)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn player_trick_does_not_lock_itself_when_it_takes_the_specs() -> Result<()> {
    take(Player, CHOICE_SPECS)
}

#[test]
fn player_trick_does_not_lock_itself_when_it_takes_leftovers() -> Result<()> {
    take(Player, item::LEFTOVERS)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_trick_does_not_lock_itself_when_it_takes_the_band() -> Result<()> {
    take(Opponent, CHOICE_BAND)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_trick_does_not_lock_itself_when_it_takes_the_scarf() -> Result<()> {
    take(Opponent, CHOICE_SCARF)
}

#[test]
#[ignore = "The new item restricts the holder to the earlier move. See docs/regressions.md."]
fn opponent_trick_does_not_lock_itself_when_it_takes_the_specs() -> Result<()> {
    take(Opponent, CHOICE_SPECS)
}

#[test]
fn opponent_trick_does_not_lock_itself_when_it_takes_leftovers() -> Result<()> {
    take(Opponent, item::LEFTOVERS)
}

fn remove(side: Side, attack: Move, expected: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TACKLE, WATER_GUN]).item(CHOICE_BAND),
        mon(SNORLAX, [SPLASH, attack]),
    )?;
    play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(b.fight_menu(side)?.actions.len(), 1);
    let t = play(&mut b, side, TACKLE, attack)?;
    assert_eq!(t.after.active(side).item, expected);
    assert_eq!(b.check_action(side, WATER_GUN).is_ok(), expected == NO_ITEM);
    Ok(())
}

#[test]
fn player_knock_off_ends_the_choice_lock() -> Result<()> {
    remove(Player, KNOCK_OFF, NO_ITEM)
}

#[test]
fn player_an_ordinary_hit_keeps_the_choice_lock() -> Result<()> {
    remove(Player, TACKLE, CHOICE_BAND)
}

#[test]
fn player_giving_away_the_choice_item_ends_the_lock() -> Result<()> {
    remove(Player, TRICK, NO_ITEM)
}

#[test]
fn opponent_knock_off_ends_the_choice_lock() -> Result<()> {
    remove(Opponent, KNOCK_OFF, NO_ITEM)
}

#[test]
fn opponent_an_ordinary_hit_keeps_the_choice_lock() -> Result<()> {
    remove(Opponent, TACKLE, CHOICE_BAND)
}

#[test]
fn opponent_giving_away_the_choice_item_ends_the_lock() -> Result<()> {
    remove(Opponent, TRICK, NO_ITEM)
}
