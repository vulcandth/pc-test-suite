use super::*;

fn ready(side: Side) -> Result<Battle> {
    battle(
        side,
        [
            mon(EEVEE, [SPLASH, ROLLOUT, DEFENSE_CURL, BATON_PASS]).level(15),
            mon(EEVEE, [SPLASH, ROLLOUT]).level(15),
        ],
        mon(SNORLAX, [SPLASH, PROTECT]).level(80),
    )
}

fn hit(b: &mut Battle, side: Side, action: impl Into<Action>) -> Result<u16> {
    b.accuracy_roll(side, 89).roll_in(24, 23).roll_in(16, 15);
    let t = play(b, side, action, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, ROLLOUT);
    Ok(t.hits[0].damage())
}

fn chain(side: Side, count: u8) -> Result<()> {
    let mut b = ready(side)?;
    let pp = b.state().active(side).pp(ROLLOUT);
    let first = hit(&mut b, side, ROLLOUT)?;
    assert!(first > 0);
    for n in 2..=count {
        let user = b.state().active(side);
        assert_eq!(user.rollout_hits(), n - 1);
        assert!(user.rolling_out());
        assert_eq!(b.fight_menu(side)?.actions, [Continue]);
        assert!(b.check_action(side, switch(2)).is_err());
        assert_eq!(hit(&mut b, side, Continue)?, first << (n - 1));
    }
    assert_eq!(b.state().active(side).pp(ROLLOUT), pp - 1);
    if count == 5 {
        assert!(!b.state().active(side).rolling_out());
        assert_eq!(b.state().active(side).rollout_hits(), 0);
        assert_eq!(hit(&mut b, side, ROLLOUT)?, first);
        assert_eq!(b.state().active(side).pp(ROLLOUT), pp - 2);
    } else {
        assert_eq!(b.state().active(side).rollout_hits(), count);
        assert_eq!(b.fight_menu(side)?.actions, [Continue]);
    }
    Ok(())
}

#[test]
fn player_fifth_rollout_ends_the_sequence_and_resets_damage() -> Result<()> {
    chain(Player, 5)
}

#[test]
fn player_fourth_rollout_keeps_the_sequence() -> Result<()> {
    chain(Player, 4)
}

#[test]
fn opponent_fifth_rollout_ends_the_sequence_and_resets_damage() -> Result<()> {
    chain(Opponent, 5)
}

#[test]
fn opponent_fourth_rollout_keeps_the_sequence() -> Result<()> {
    chain(Opponent, 4)
}

fn reset(side: Side, reply: Move) -> Result<()> {
    let mut b = ready(side)?;
    let first = hit(&mut b, side, ROLLOUT)?;
    if reply == SPLASH {
        b.accuracy_roll(side, 90);
    }
    let t = play(&mut b, side, Continue, reply)?;
    assert!(t.hits.is_empty());
    assert!(!t.after.active(side).rolling_out());
    assert_eq!(t.after.active(side).rollout_hits(), 0);
    b.check_action(side, switch(2))?;
    assert_eq!(hit(&mut b, side, ROLLOUT)?, first);
    Ok(())
}

#[test]
fn player_a_miss_resets_rollout_damage() -> Result<()> {
    reset(Player, SPLASH)
}

#[test]
fn player_protect_resets_rollout_damage() -> Result<()> {
    reset(Player, PROTECT)
}

#[test]
fn opponent_a_miss_resets_rollout_damage() -> Result<()> {
    reset(Opponent, SPLASH)
}

#[test]
fn opponent_protect_resets_rollout_damage() -> Result<()> {
    reset(Opponent, PROTECT)
}

fn curl(side: Side, next: Action, boost: bool) -> Result<()> {
    let mut baseline = ready(side)?;
    let normal = hit(&mut baseline, side, ROLLOUT)?;
    let mut b = ready(side)?;
    play(&mut b, side, DEFENSE_CURL, SPLASH)?;
    assert!(b.state().active(side).curled());
    let t = play(&mut b, side, next, SPLASH)?;
    let user = t.after.active(side);
    if next == Action::Move(BATON_PASS) {
        assert_eq!(user.slot, 2);
        assert_eq!(user.stage(Defense), 1);
    }
    let loss = hit(&mut b, side, ROLLOUT)?;
    assert_eq!(loss, if boost { normal * 2 } else { normal });
    assert_eq!(user.curled(), boost);
    Ok(())
}

#[test]
fn player_defense_curl_survives_an_unrelated_move() -> Result<()> {
    curl(Player, Action::Move(SPLASH), true)
}

#[test]
fn player_two_defense_curls_give_one_rollout_bonus() -> Result<()> {
    curl(Player, Action::Move(DEFENSE_CURL), true)
}

#[test]
fn player_a_switch_removes_the_rollout_bonus() -> Result<()> {
    curl(Player, switch(2), false)
}

#[test]
fn player_baton_pass_transfers_defense_without_the_rollout_bonus() -> Result<()> {
    curl(Player, Action::Move(BATON_PASS), false)
}

#[test]
fn opponent_defense_curl_survives_an_unrelated_move() -> Result<()> {
    curl(Opponent, Action::Move(SPLASH), true)
}

#[test]
fn opponent_two_defense_curls_give_one_rollout_bonus() -> Result<()> {
    curl(Opponent, Action::Move(DEFENSE_CURL), true)
}

#[test]
fn opponent_a_switch_removes_the_rollout_bonus() -> Result<()> {
    curl(Opponent, switch(2), false)
}

#[test]
fn opponent_baton_pass_transfers_defense_without_the_rollout_bonus() -> Result<()> {
    curl(Opponent, Action::Move(BATON_PASS), false)
}
