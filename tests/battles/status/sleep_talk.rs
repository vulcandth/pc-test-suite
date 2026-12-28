use super::*;

// Swords Dance is the only available move. Dig and Fly both need a charge turn.
fn selection(side: Side, moves: &[Move]) -> Result<()> {
    let user = mon(EEVEE, moves).status(Status::Sleep(3));
    let mut b = builder(side, user, mon(SNORLAX, [SPLASH]))
        .frame_budget(400)
        .start()?;
    let result = play(&mut b, side, SLEEP_TALK, SPLASH);
    // A loop can prevent the end of the turn. Check the actual messages first.
    let repeats =
        b.messages().as_slice().windows(3).any(|run| {
            run[0] == run[1] && run[1] == run[2] && run[0].ends_with("used Sleep Talk!")
        });
    assert!(!repeats, "Sleep Talk repeated at least three times");
    let t = result?;
    let called = t
        .messages
        .as_slice()
        .iter()
        .filter_map(|line| line.split_once(" used ").map(|(_, name)| name))
        .nth(1);
    assert_eq!(called, Some("Swords Dance!"));
    let before = t.before.active(side);
    let after = t.after.active(side);
    assert_eq!(after.stage(Attack), 2);
    t.messages
        .assert_order(&["used Sleep Talk!", "used Swords Dance!"]);
    assert_eq!(after.pp(SLEEP_TALK), before.pp(SLEEP_TALK) - 1);
    assert_eq!(after.pp(SWORDS_DANCE), before.pp(SWORDS_DANCE));
    Ok(())
}

fn permitted(side: Side, movement: Move, points: u8, expected: i8) -> Result<()> {
    let user = mon(EEVEE, [SLEEP_TALK, DIG, FLY, movement])
        .status(Status::Sleep(3))
        .pp(movement, points);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SLEEP_TALK, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.stage(Attack), expected);
    assert_eq!(after.pp(movement), points);
    assert!(!after.charging());
    assert_eq!(t.messages.contains("But it failed"), expected == 0);
    Ok(())
}

fn wake(side: Side, count: u8, stage: i8) -> Result<()> {
    let user = mon(EEVEE, [DIG, FLY, SWORDS_DANCE, SLEEP_TALK]).status(Status::Sleep(count));
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SLEEP_TALK, SPLASH)?;
    assert_eq!(t.after.active(side).stage(Attack), stage);
    assert_eq!(t.messages.contains("woke up!"), count == 1);
    Ok(())
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_two_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Player, &[SLEEP_TALK, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_two_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, SLEEP_TALK])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Player, &[SLEEP_TALK, SWORDS_DANCE, DIG])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_1_dance_in_3() -> Result<()> {
    selection(Player, &[SLEEP_TALK, DIG, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, SLEEP_TALK, DIG])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_2_dance_in_3() -> Result<()> {
    selection(Player, &[DIG, SLEEP_TALK, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_3_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, DIG, SLEEP_TALK])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn player_three_moves_talk_in_3_dance_in_2() -> Result<()> {
    selection(Player, &[DIG, SWORDS_DANCE, SLEEP_TALK])
}

#[test]
fn player_four_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Player, &[SLEEP_TALK, SWORDS_DANCE, DIG, FLY])
}

#[test]
fn player_four_moves_talk_in_1_dance_in_3() -> Result<()> {
    selection(Player, &[SLEEP_TALK, DIG, SWORDS_DANCE, FLY])
}

#[test]
fn player_four_moves_talk_in_1_dance_in_4() -> Result<()> {
    selection(Player, &[SLEEP_TALK, DIG, FLY, SWORDS_DANCE])
}

#[test]
fn player_four_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, SLEEP_TALK, DIG, FLY])
}

#[test]
fn player_four_moves_talk_in_2_dance_in_3() -> Result<()> {
    selection(Player, &[DIG, SLEEP_TALK, SWORDS_DANCE, FLY])
}

#[test]
fn player_four_moves_talk_in_2_dance_in_4() -> Result<()> {
    selection(Player, &[DIG, SLEEP_TALK, FLY, SWORDS_DANCE])
}

#[test]
fn player_four_moves_talk_in_3_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, DIG, SLEEP_TALK, FLY])
}

#[test]
fn player_four_moves_talk_in_3_dance_in_2() -> Result<()> {
    selection(Player, &[DIG, SWORDS_DANCE, SLEEP_TALK, FLY])
}

#[test]
fn player_four_moves_talk_in_3_dance_in_4() -> Result<()> {
    selection(Player, &[DIG, FLY, SLEEP_TALK, SWORDS_DANCE])
}

#[test]
fn player_four_moves_talk_in_4_dance_in_1() -> Result<()> {
    selection(Player, &[SWORDS_DANCE, DIG, FLY, SLEEP_TALK])
}

#[test]
fn player_four_moves_talk_in_4_dance_in_2() -> Result<()> {
    selection(Player, &[DIG, SWORDS_DANCE, FLY, SLEEP_TALK])
}

#[test]
fn player_four_moves_talk_in_4_dance_in_3() -> Result<()> {
    selection(Player, &[DIG, FLY, SWORDS_DANCE, SLEEP_TALK])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_two_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_two_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, SLEEP_TALK])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, SWORDS_DANCE, DIG])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_1_dance_in_3() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, DIG, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, SLEEP_TALK, DIG])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_2_dance_in_3() -> Result<()> {
    selection(Opponent, &[DIG, SLEEP_TALK, SWORDS_DANCE])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_3_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, DIG, SLEEP_TALK])
}

#[test]
#[ignore = "Empty move slots displace the Sleep Talk selection. See docs/regressions.md."]
fn opponent_three_moves_talk_in_3_dance_in_2() -> Result<()> {
    selection(Opponent, &[DIG, SWORDS_DANCE, SLEEP_TALK])
}

#[test]
fn opponent_four_moves_talk_in_1_dance_in_2() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, SWORDS_DANCE, DIG, FLY])
}

#[test]
fn opponent_four_moves_talk_in_1_dance_in_3() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, DIG, SWORDS_DANCE, FLY])
}

#[test]
fn opponent_four_moves_talk_in_1_dance_in_4() -> Result<()> {
    selection(Opponent, &[SLEEP_TALK, DIG, FLY, SWORDS_DANCE])
}

#[test]
fn opponent_four_moves_talk_in_2_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, SLEEP_TALK, DIG, FLY])
}

#[test]
fn opponent_four_moves_talk_in_2_dance_in_3() -> Result<()> {
    selection(Opponent, &[DIG, SLEEP_TALK, SWORDS_DANCE, FLY])
}

#[test]
fn opponent_four_moves_talk_in_2_dance_in_4() -> Result<()> {
    selection(Opponent, &[DIG, SLEEP_TALK, FLY, SWORDS_DANCE])
}

#[test]
fn opponent_four_moves_talk_in_3_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, DIG, SLEEP_TALK, FLY])
}

#[test]
fn opponent_four_moves_talk_in_3_dance_in_2() -> Result<()> {
    selection(Opponent, &[DIG, SWORDS_DANCE, SLEEP_TALK, FLY])
}

#[test]
fn opponent_four_moves_talk_in_3_dance_in_4() -> Result<()> {
    selection(Opponent, &[DIG, FLY, SLEEP_TALK, SWORDS_DANCE])
}

#[test]
fn opponent_four_moves_talk_in_4_dance_in_1() -> Result<()> {
    selection(Opponent, &[SWORDS_DANCE, DIG, FLY, SLEEP_TALK])
}

#[test]
fn opponent_four_moves_talk_in_4_dance_in_2() -> Result<()> {
    selection(Opponent, &[DIG, SWORDS_DANCE, FLY, SLEEP_TALK])
}

#[test]
fn opponent_four_moves_talk_in_4_dance_in_3() -> Result<()> {
    selection(Opponent, &[DIG, FLY, SWORDS_DANCE, SLEEP_TALK])
}

both_sides!(
    a_called_move_can_have_zero_pp,
    permitted(SWORDS_DANCE, 0, 2)
);
both_sides!(a_called_move_keeps_one_pp, permitted(SWORDS_DANCE, 1, 2));
both_sides!(metronome_is_ineligible, permitted(METRONOME, 1, 0));
both_sides!(solar_beam_is_ineligible, permitted(SOLAR_BEAM, 1, 0));
both_sides!(sketch_is_ineligible, permitted(SKETCH, 1, 0));
both_sides!(sleep_talk_fails_on_the_wake_turn, wake(1, 0));
both_sides!(sleep_talk_works_on_the_last_sleep_turn, wake(2, 2));
