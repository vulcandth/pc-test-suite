use super::*;

fn restriction(user: &Active, effect: Move) -> (Option<Move>, u8) {
    match effect {
        ENCORE => (user.encored_move, user.encore_turns),
        DISABLE => (user.disabled_move, user.disable_turns),
        _ => unreachable!(),
    }
}

// The replacement knows the same move in the same slot. It has not used the move.
fn history(side: Side, movement: Move, effect: Move, reserve: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, movement]);
    let mut team = vec![user.clone()];
    if reserve {
        team.push(user);
    }
    let mut b = battle(side, team, mon(SNORLAX, [effect]))?;
    let t = play(&mut b, side, movement, effect)?;
    assert_eq!(t.first, side);
    let active = t.after.active(side);
    assert_eq!(active.slot, if reserve { 2 } else { 1 });
    let expected = if reserve { None } else { Some(movement) };
    assert_eq!(restriction(active, effect).0, expected);
    Ok(())
}

fn recall(side: Side, effect: Move, choice: Action, turns: u8) -> Result<()> {
    let user = mon(MEW, [SPLASH, TACKLE]);
    let mut b = battle(side, [user.clone(), user], mon(SNORLAX, [SPLASH, effect]))?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, choice, effect)?;
    assert_eq!(restriction(t.after.active(side), effect).1, turns);
    Ok(())
}

fn disable(side: Side, choice: Move, retained: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, BATON_PASS, TACKLE]);
    let mut b = battle(side, [user.clone(), user], mon(SNORLAX, [DISABLE, SPLASH]))?;
    let t = play(&mut b, side, SPLASH, DISABLE)?;
    assert_eq!(t.after.active(side).disabled_move, Some(SPLASH));
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(
        t.after.active(side).disabled_move,
        retained.then_some(SPLASH)
    );
    assert_eq!(b.check_action(side, SPLASH).is_err(), retained);
    Ok(())
}

#[test]
fn player_encore_cannot_select_the_previous_members_baton_pass() -> Result<()> {
    history(Player, BATON_PASS, ENCORE, true)
}

#[test]
fn player_encore_can_select_baton_pass_without_a_reserve() -> Result<()> {
    history(Player, BATON_PASS, ENCORE, false)
}

#[test]
fn player_encore_cannot_select_the_previous_members_u_turn() -> Result<()> {
    history(Player, U_TURN, ENCORE, true)
}

#[test]
fn player_encore_can_select_u_turn_without_a_reserve() -> Result<()> {
    history(Player, U_TURN, ENCORE, false)
}

#[test]
fn player_encore_cannot_select_the_previous_members_volt_switch() -> Result<()> {
    history(Player, VOLT_SWITCH, ENCORE, true)
}

#[test]
fn player_encore_can_select_volt_switch_without_a_reserve() -> Result<()> {
    history(Player, VOLT_SWITCH, ENCORE, false)
}

#[test]
fn player_encore_cannot_select_the_previous_members_splash() -> Result<()> {
    recall(Player, ENCORE, switch(2), 0)
}

#[test]
fn player_encore_can_select_splash_when_the_lead_stays() -> Result<()> {
    recall(Player, ENCORE, SPLASH.into(), 3)
}

#[test]
fn player_disable_cannot_select_the_previous_members_baton_pass() -> Result<()> {
    history(Player, BATON_PASS, DISABLE, true)
}

#[test]
fn player_disable_can_select_baton_pass_without_a_reserve() -> Result<()> {
    history(Player, BATON_PASS, DISABLE, false)
}

#[test]
fn player_disable_cannot_select_the_previous_members_u_turn() -> Result<()> {
    history(Player, U_TURN, DISABLE, true)
}

#[test]
fn player_disable_can_select_u_turn_without_a_reserve() -> Result<()> {
    history(Player, U_TURN, DISABLE, false)
}

#[test]
fn player_disable_cannot_select_the_previous_members_volt_switch() -> Result<()> {
    history(Player, VOLT_SWITCH, DISABLE, true)
}

#[test]
fn player_disable_can_select_volt_switch_without_a_reserve() -> Result<()> {
    history(Player, VOLT_SWITCH, DISABLE, false)
}

#[test]
fn player_disable_cannot_select_the_previous_members_splash() -> Result<()> {
    recall(Player, DISABLE, switch(2), 0)
}

#[test]
fn player_disable_can_select_splash_when_the_lead_stays() -> Result<()> {
    recall(Player, DISABLE, SPLASH.into(), 4)
}

#[test]
fn player_baton_pass_removes_an_active_disable() -> Result<()> {
    disable(Player, BATON_PASS, false)
}

#[test]
fn player_tackle_keeps_an_active_disable() -> Result<()> {
    disable(Player, TACKLE, true)
}

#[test]
#[ignore = "The opponent keeps a previous move after Baton Pass. See docs/regressions.md."]
fn opponent_encore_cannot_select_the_previous_members_baton_pass() -> Result<()> {
    history(Opponent, BATON_PASS, ENCORE, true)
}

#[test]
fn opponent_encore_can_select_baton_pass_without_a_reserve() -> Result<()> {
    history(Opponent, BATON_PASS, ENCORE, false)
}

#[test]
fn opponent_encore_cannot_select_the_previous_members_u_turn() -> Result<()> {
    history(Opponent, U_TURN, ENCORE, true)
}

#[test]
fn opponent_encore_can_select_u_turn_without_a_reserve() -> Result<()> {
    history(Opponent, U_TURN, ENCORE, false)
}

#[test]
fn opponent_encore_cannot_select_the_previous_members_volt_switch() -> Result<()> {
    history(Opponent, VOLT_SWITCH, ENCORE, true)
}

#[test]
fn opponent_encore_can_select_volt_switch_without_a_reserve() -> Result<()> {
    history(Opponent, VOLT_SWITCH, ENCORE, false)
}

#[test]
fn opponent_encore_cannot_select_the_previous_members_splash() -> Result<()> {
    recall(Opponent, ENCORE, switch(2), 0)
}

#[test]
fn opponent_encore_can_select_splash_when_the_lead_stays() -> Result<()> {
    recall(Opponent, ENCORE, SPLASH.into(), 3)
}

#[test]
#[ignore = "The opponent keeps a previous move after Baton Pass. See docs/regressions.md."]
fn opponent_disable_cannot_select_the_previous_members_baton_pass() -> Result<()> {
    history(Opponent, BATON_PASS, DISABLE, true)
}

#[test]
fn opponent_disable_can_select_baton_pass_without_a_reserve() -> Result<()> {
    history(Opponent, BATON_PASS, DISABLE, false)
}

#[test]
fn opponent_disable_cannot_select_the_previous_members_u_turn() -> Result<()> {
    history(Opponent, U_TURN, DISABLE, true)
}

#[test]
fn opponent_disable_can_select_u_turn_without_a_reserve() -> Result<()> {
    history(Opponent, U_TURN, DISABLE, false)
}

#[test]
fn opponent_disable_cannot_select_the_previous_members_volt_switch() -> Result<()> {
    history(Opponent, VOLT_SWITCH, DISABLE, true)
}

#[test]
fn opponent_disable_can_select_volt_switch_without_a_reserve() -> Result<()> {
    history(Opponent, VOLT_SWITCH, DISABLE, false)
}

#[test]
fn opponent_disable_cannot_select_the_previous_members_splash() -> Result<()> {
    recall(Opponent, DISABLE, switch(2), 0)
}

#[test]
fn opponent_disable_can_select_splash_when_the_lead_stays() -> Result<()> {
    recall(Opponent, DISABLE, SPLASH.into(), 4)
}

#[test]
fn opponent_baton_pass_removes_an_active_disable() -> Result<()> {
    disable(Opponent, BATON_PASS, false)
}

#[test]
fn opponent_tackle_keeps_an_active_disable() -> Result<()> {
    disable(Opponent, TACKLE, true)
}

fn incoming(side: Side, restriction_move: Move, known: Move) -> Result<()> {
    let team = [mon(MEW, [SPLASH, BATON_PASS]), mon(EEVEE, [known, TACKLE])];
    let mut b = battle(side, team, mon(SNORLAX, [restriction_move]))?;
    let t = play(&mut b, side, BATON_PASS, restriction_move)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).species, EEVEE);
    assert_eq!(restriction(t.after.active(side), restriction_move).0, None);
    Ok(())
}

fn sketch(side: Side, choice: Move, expected: Move) -> Result<()> {
    let team = [mon(MEW, [choice]), mon(EEVEE, [TACKLE])];
    let mut b = battle(side, team, mon(SMEARGLE, [SKETCH]))?;
    // Mew and Smeargle both have 100 base Speed in this game.
    b.speed_tie_roll(u8::from(side == Player));
    if matches!(choice, U_TURN | VOLT_SWITCH) {
        b.roll_in(24, 23);
    }
    let t = play(&mut b, side, choice, SKETCH)?;
    assert_eq!(t.first, side);
    assert!(!t.after.active(side.other()).fainted());
    assert_eq!(
        t.after.active(side).slot,
        if choice == SPLASH { 1 } else { 2 }
    );
    assert_eq!(t.after.active(side.other()).moves[0], expected);
    Ok(())
}

#[test]
fn player_a_different_slot_cannot_inherit_disable() -> Result<()> {
    incoming(Player, DISABLE, BATON_PASS)
}

#[test]
fn player_disable_fails_if_the_reserve_lacks_baton_pass() -> Result<()> {
    incoming(Player, DISABLE, SPLASH)
}

#[test]
fn player_a_different_slot_cannot_inherit_encore() -> Result<()> {
    incoming(Player, ENCORE, BATON_PASS)
}

#[test]
fn player_encore_fails_if_the_reserve_lacks_baton_pass() -> Result<()> {
    incoming(Player, ENCORE, SPLASH)
}

#[test]
fn player_sketch_cannot_copy_a_departing_members_baton_pass() -> Result<()> {
    sketch(Player, BATON_PASS, SKETCH)
}

#[test]
fn player_sketch_cannot_copy_a_departing_members_u_turn() -> Result<()> {
    sketch(Player, U_TURN, SKETCH)
}

#[test]
fn player_sketch_copies_splash_if_the_user_stays() -> Result<()> {
    sketch(Player, SPLASH, SPLASH)
}

#[test]
#[ignore = "The opponent keeps a previous move after Baton Pass. See docs/regressions.md."]
fn opponent_a_different_slot_cannot_inherit_disable() -> Result<()> {
    incoming(Opponent, DISABLE, BATON_PASS)
}

#[test]
fn opponent_disable_fails_if_the_reserve_lacks_baton_pass() -> Result<()> {
    incoming(Opponent, DISABLE, SPLASH)
}

#[test]
#[ignore = "The opponent keeps a previous move after Baton Pass. See docs/regressions.md."]
fn opponent_a_different_slot_cannot_inherit_encore() -> Result<()> {
    incoming(Opponent, ENCORE, BATON_PASS)
}

#[test]
fn opponent_encore_fails_if_the_reserve_lacks_baton_pass() -> Result<()> {
    incoming(Opponent, ENCORE, SPLASH)
}

#[test]
#[ignore = "The opponent keeps a previous move after Baton Pass. See docs/regressions.md."]
fn opponent_sketch_cannot_copy_a_departing_members_baton_pass() -> Result<()> {
    sketch(Opponent, BATON_PASS, SKETCH)
}

#[test]
fn opponent_sketch_cannot_copy_a_departing_members_u_turn() -> Result<()> {
    sketch(Opponent, U_TURN, SKETCH)
}

#[test]
fn opponent_sketch_copies_splash_if_the_user_stays() -> Result<()> {
    sketch(Opponent, SPLASH, SPLASH)
}

#[test]
fn player_sketch_cannot_copy_a_departing_members_volt_switch() -> Result<()> {
    sketch(Player, VOLT_SWITCH, SKETCH)
}

#[test]
fn opponent_sketch_cannot_copy_a_departing_members_volt_switch() -> Result<()> {
    sketch(Opponent, VOLT_SWITCH, SKETCH)
}
