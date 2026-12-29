use crate::support::sides::{battle, both_sides, held, play};
use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(SMEARGLE, [TACKLE, SKETCH, SPLASH])
        .ability(ability::OWN_TEMPO)
        .pp(TACKLE, 9)
        .pp_ups(TACKLE, 1)
}

fn target() -> Mon {
    mon(JOLTEON, [GROWL, SPLASH]).pp(GROWL, 1).pp_ups(GROWL, 2)
}

fn learns(side: Side, choice: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(
        t.after.active(side).moves,
        [TACKLE, expected, SPLASH, NO_MOVE]
    );
    Ok(())
}

fn full_pp(side: Side, pp: u8) -> Result<()> {
    let mut b = battle(
        side,
        user(),
        mon(JOLTEON, [GROWL]).pp(GROWL, pp).pp_ups(GROWL, 2),
    )?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    assert_eq!(t.after.active(side.other()).pp(GROWL), pp - 1);
    let copied = t.after.active(side);
    assert_eq!((copied.pp(GROWL), copied.pp_ups(GROWL)), (40, 0));
    Ok(())
}

fn adjacent(side: Side, choice: Move) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    let user = t.after.active(side);
    assert_eq!((user.pp(TACKLE), user.pp_ups(TACKLE)), (9, 1));
    Ok(())
}

fn record(side: Side, choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, SKETCH, choice)?;
    let record = b.party(side, 1)?;
    assert_eq!(record.moves[1], movement);
    assert_eq!(record.pp(movement), pp);
    Ok(())
}

fn return_to_field(side: Side, choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = battle(side, [user(), mon(EEVEE, [SPLASH])], target())?;
    play(&mut b, side, SKETCH, choice)?;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    let member = t.after.active(side);
    assert_eq!(member.moves[1], movement);
    assert_eq!(member.pp(movement), pp);
    Ok(())
}

fn use_move(side: Side, choice: Move, can_use: bool) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, SKETCH, choice)?;
    if can_use {
        let t = play(&mut b, side, GROWL, SPLASH)?;
        assert_eq!(t.after.active(side.other()).stage(Attack), -1);
        assert_eq!(b.party(side, 1)?.pp(GROWL), 39);
    } else {
        assert!(b.check_action(side, GROWL).is_err());
    }
    Ok(())
}

fn slot_four(side: Side, last: Move, expected: Move) -> Result<()> {
    let user = mon(SMEARGLE, [SPLASH, TACKLE, last, SKETCH]);
    let mut b = battle(side, user, target())?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    let expected = [SPLASH, TACKLE, last, expected];
    assert_eq!(t.after.active(side).moves, expected);
    assert_eq!(b.party(side, 1)?.moves, expected);
    Ok(())
}

fn red_card(side: Side, item: Item, slot: u8, expected: Move) -> Result<()> {
    let target = mon(JOLTEON, [TACKLE]);
    let user = mon(SMEARGLE, [SKETCH]).item(item);
    let mut b = battle(side, user, [target, mon(EEVEE, [TACKLE])])?;
    b.roll_in(24, 23);
    let t = play(&mut b, side, SKETCH, TACKLE)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after_first.active(side.other()).slot, slot);
    assert_eq!(t.after.active(side).moves[0], expected);
    Ok(())
}

fn struggle(side: Side, pp: u8, expected: Move) -> Result<()> {
    let target = mon(JOLTEON, [GROWL]).pp(GROWL, pp);
    let mut b = battle(side, user(), target)?;
    let t = play(&mut b, side, SKETCH, if pp == 0 { STRUGGLE } else { GROWL })?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

fn response(side: Side, action: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [action]))?;
    let t = play(&mut b, side, SKETCH, action)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

fn berry(side: Side, choice: Move, expected: Item) -> Result<()> {
    let mut b = battle(side, user().item(item::LEPPA_BERRY), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    if expected == item::NO_ITEM {
        assert_eq!(t.after.active(side).pp(SKETCH), 1);
    } else {
        assert_eq!(t.after.active(side).pp(GROWL), 40);
    }
    held(&b, side, expected)
}

fn band(side: Side, choice: Move, free: bool) -> Result<()> {
    let mut b = battle(side, user().item(item::CHOICE_BAND), target())?;
    play(&mut b, side, choice, GROWL)?;
    let menu = b.fight_menu(side)?;
    assert_eq!(menu.actions.contains(&Action::Move(TACKLE)), free);
    assert_eq!(
        menu.blocked
            .contains(&(TACKLE, MoveRestriction::ChoiceItem)),
        !free
    );
    Ok(())
}

// Both users have the same moves when Jolteon enters.
fn transformed(side: Side, copy: bool, expected: Move) -> Result<()> {
    let fish = mon(MAGIKARP, [SPLASH, SKETCH]);
    let (user, choice) = if copy {
        (mon(DITTO, [TRANSFORM]).ability(ability::LIMBER), TRANSFORM)
    } else {
        (fish.clone(), SPLASH)
    };
    let mut b = battle(side, user, [fish, target()])?;
    play(&mut b, side, choice, SPLASH)?;
    play(&mut b, side, SPLASH, switch(2))?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.before.active(side).transformed(), copy);
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

fn last_move(side: Side, choice: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [choice]))?;
    if choice == METRONOME {
        b.rolls([SWORDS_DANCE.id()]);
    }
    let t = play(&mut b, side, SKETCH, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after_first.active(side.other()).stage(Attack), 2);
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

// The game retains only the player's team after the exit.
fn victory(choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(SMEARGLE, [SKETCH, SPLASH, QUICK_ATTACK]),
        target().hp(1),
    )?;
    b.turn(SKETCH, choice)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    let record = b.party(Player, 1)?;
    assert_eq!(record.moves[0], movement);
    assert_eq!(record.pp(movement), pp);
    Ok(())
}

#[test]
fn a_trainer_victory_keeps_the_learned_move() -> Result<()> {
    victory(GROWL, GROWL, 40)
}

#[test]
fn a_trainer_victory_keeps_the_spent_sketch_after_a_duplicate() -> Result<()> {
    victory(SPLASH, SKETCH, 0)
}

both_sides!(replaces_only_the_sketch_slot, learns(GROWL, GROWL));

both_sides!(cannot_duplicate_a_known_move, learns(SPLASH, SKETCH));

both_sides!(last_pp_gives_a_full_move_without_pp_ups, full_pp(1));

both_sides!(extra_pp_does_not_increase_the_new_maximum, full_pp(52));

both_sides!(a_new_move_preserves_adjacent_pp, adjacent(GROWL));

both_sides!(a_duplicate_preserves_adjacent_pp, adjacent(SPLASH));

both_sides!(
    the_party_learns_growl_with_full_pp,
    record(GROWL, GROWL, 40)
);

both_sides!(
    the_party_keeps_an_empty_sketch_after_a_duplicate,
    record(SPLASH, SKETCH, 0)
);

both_sides!(
    a_switch_keeps_the_new_move,
    return_to_field(GROWL, GROWL, 40)
);

both_sides!(
    a_switch_keeps_the_spent_sketch,
    return_to_field(SPLASH, SKETCH, 0)
);

both_sides!(the_new_move_works_next_turn, use_move(GROWL, true));

both_sides!(a_duplicate_does_not_enable_growl, use_move(SPLASH, false));

both_sides!(can_replace_slot_four, slot_four(PROTECT, GROWL));

both_sides!(
    slot_three_can_block_a_duplicate_in_slot_four,
    slot_four(GROWL, SKETCH)
);

both_sides!(
    red_card_prevents_a_copy_of_the_departing_move,
    red_card(item::RED_CARD, 2, SKETCH)
);

both_sides!(
    tackle_can_be_copied_without_red_card,
    red_card(item::NO_ITEM, 1, TACKLE)
);

both_sides!(cannot_learn_struggle, struggle(0, SKETCH));

both_sides!(can_learn_the_last_available_growl, struggle(1, GROWL));

both_sides!(
    cannot_copy_substitute_through_its_doll,
    response(SUBSTITUTE, SKETCH)
);

both_sides!(
    can_copy_protect_through_protection,
    response(PROTECT, PROTECT)
);

both_sides!(
    a_duplicate_uses_leppa_berry_to_restore_sketch,
    berry(SPLASH, item::NO_ITEM)
);

both_sides!(
    learning_a_move_keeps_leppa_berry,
    berry(GROWL, item::LEPPA_BERRY)
);

both_sides!(a_new_move_releases_choice_band, band(SKETCH, true));

both_sides!(
    splash_keeps_the_choice_band_lock,
    band(SPLASH, false),
    ignore_both = "The Choice item selects a different move slot. See docs/regressions.md."
);

both_sides!(
    a_transformed_user_cannot_learn_growl,
    transformed(true, SKETCH)
);

both_sides!(
    the_same_moves_allow_growl_without_transform,
    transformed(false, GROWL)
);

#[test]
#[ignore = "Sketch cannot learn Metronome from the last move. See docs/regressions.md."]
fn player_copies_metronome_instead_of_the_called_move() -> Result<()> {
    last_move(Player, METRONOME, METRONOME)
}

#[test]
#[ignore = "Sketch cannot learn Metronome from the last move. See docs/regressions.md."]
fn opponent_copies_metronome_instead_of_the_called_move() -> Result<()> {
    last_move(Opponent, METRONOME, METRONOME)
}

both_sides!(
    copies_swords_dance_when_selected_directly,
    last_move(SWORDS_DANCE, SWORDS_DANCE)
);
