use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

// Fill all four slots to isolate the rule for move 0 from the check for known moves.
fn user() -> Mon {
    mon(CLEFAIRY, [GROWL, METRONOME, AGILITY, SPLASH]).pp(METRONOME, 4)
}

fn draw(side: Side, candidate: Move, rejected: bool) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    let rolls = [candidate.id(), SWORDS_DANCE.id()];
    b.optional_rolls(rolls);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    assert_eq!(t.optional_rolls, rolls[..if rejected { 2 } else { 1 }]);
    assert_eq!(
        t.after.active(side).stage(Attack),
        if rejected { 2 } else { 0 }
    );
    Ok(())
}

fn known(side: Side, moves: [Move; 4], known: bool) -> Result<()> {
    let user = mon(CLEFAIRY, moves);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    b.optional_rolls([SWORDS_DANCE.id(), DEFENSE_CURL.id()]);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    let active = t.after.active(side);
    let expected = if known { (0, 1) } else { (2, 0) };
    assert_eq!((active.stage(Attack), active.stage(Defense)), expected);
    Ok(())
}

fn cost(side: Side, choice: Move, expected: u8) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    b.optional_rolls([STRUGGLE.id(), METRONOME.id(), DEFENSE_CURL.id()]);
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(t.after.active(side).pp(METRONOME), expected);
    assert_eq!(b.party(side, 1)?.pp(METRONOME), expected);
    Ok(())
}

fn pressure(side: Side, ability: Ability, called: Move, expected: u8) -> Result<()> {
    let mut b = battle(side, user(), mon(MEWTWO, [SPLASH]).ability(ability))?;
    b.rolls([called.id()]);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(called == TACKLE));
    assert_eq!(t.after.active(side).pp(METRONOME), expected);
    Ok(())
}

fn recoil(side: Side, choice: Move, has_recoil: bool) -> Result<()> {
    let user = mon(CLEFAIRY, [METRONOME]).ability(ability::CUTE_CHARM);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    b.rolls([choice.id()]).roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    let damage = t.hits[0].damage();
    assert!(damage >= 3);
    let lost = t.before.active(side).hp - t.after.active(side).hp;
    assert_eq!(lost, if has_recoil { damage / 3 } else { 0 });
    Ok(())
}

fn boundary(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    b.rolls([movement.id()]);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    assert_eq!(t.hits[0].movement, movement);
    Ok(())
}

both_sides!(rejects_no_move_and_tries_again, draw(NO_MOVE, true));

both_sides!(rejects_counter_and_tries_again, draw(COUNTER, true));

both_sides!(
    rejects_destiny_bond_and_tries_again,
    draw(DESTINY_BOND, true)
);

both_sides!(rejects_endure_and_tries_again, draw(ENDURE, true));

both_sides!(rejects_metronome_and_tries_again, draw(METRONOME, true));

both_sides!(rejects_mirror_coat_and_tries_again, draw(MIRROR_COAT, true));

both_sides!(rejects_protect_and_tries_again, draw(PROTECT, true));

both_sides!(rejects_sketch_and_tries_again, draw(SKETCH, true));

both_sides!(rejects_sleep_talk_and_tries_again, draw(SLEEP_TALK, true));

both_sides!(rejects_thief_and_tries_again, draw(THIEF, true));

both_sides!(rejects_transform_and_tries_again, draw(TRANSFORM, true));

both_sides!(rejects_struggle_and_tries_again, draw(STRUGGLE, true));

both_sides!(
    accepts_defense_curl_on_the_first_try,
    draw(DEFENSE_CURL, false)
);

both_sides!(accepts_nasty_plot_on_the_first_try, draw(NASTY_PLOT, false));

both_sides!(
    rejects_swords_dance_in_slot_1,
    known([SWORDS_DANCE, METRONOME, AGILITY, SPLASH], true)
);

both_sides!(
    accepts_swords_dance_with_tackle_in_slot_1,
    known([TACKLE, METRONOME, AGILITY, SPLASH], false)
);

both_sides!(
    rejects_swords_dance_in_slot_2,
    known([GROWL, SWORDS_DANCE, METRONOME, SPLASH], true)
);

both_sides!(
    accepts_swords_dance_with_tackle_in_slot_2,
    known([GROWL, TACKLE, METRONOME, SPLASH], false)
);

both_sides!(
    rejects_swords_dance_in_slot_3,
    known([GROWL, AGILITY, SWORDS_DANCE, METRONOME], true)
);

both_sides!(
    accepts_swords_dance_with_tackle_in_slot_3,
    known([GROWL, AGILITY, TACKLE, METRONOME], false)
);

both_sides!(
    rejects_swords_dance_in_slot_4,
    known([METRONOME, AGILITY, SPLASH, SWORDS_DANCE], true)
);

both_sides!(
    accepts_swords_dance_with_tackle_in_slot_4,
    known([METRONOME, AGILITY, SPLASH, TACKLE], false)
);

both_sides!(two_rejections_still_cost_one_pp, cost(METRONOME, 3));

both_sides!(splash_does_not_spend_metronome_pp, cost(SPLASH, 4));

#[test]
#[ignore = "Pressure does not increase the PP cost of the called attack. See docs/regressions.md."]
fn player_called_tackle_spends_an_extra_pp_against_pressure() -> Result<()> {
    pressure(Player, ability::PRESSURE, TACKLE, 2)
}

#[test]
#[ignore = "Pressure does not increase the PP cost of the called attack. See docs/regressions.md."]
fn opponent_called_tackle_spends_an_extra_pp_against_pressure() -> Result<()> {
    pressure(Opponent, ability::PRESSURE, TACKLE, 2)
}

both_sides!(
    called_tackle_spends_one_pp_without_pressure,
    pressure(ability::INSOMNIA, TACKLE, 3)
);

both_sides!(
    called_defense_curl_ignores_pressure,
    pressure(ability::PRESSURE, DEFENSE_CURL, 3)
);

both_sides!(
    called_defense_curl_spends_one_pp_without_pressure,
    pressure(ability::INSOMNIA, DEFENSE_CURL, 3)
);

both_sides!(called_flare_blitz_costs_recoil, recoil(FLARE_BLITZ, true));

both_sides!(called_tackle_has_no_recoil, recoil(TACKLE, false));

both_sides!(can_call_the_first_move, boundary(ACROBATICS));

both_sides!(can_call_the_move_before_struggle, boundary(DISARM_VOICE));
