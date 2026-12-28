use super::*;

fn ready(side: Side) -> Result<Battle> {
    let user = mon(EEVEE, [PROTECT, ENDURE, SPLASH]);
    let foe = mon(SNORLAX, [SPLASH]);
    match side {
        Player => Battle::new(user, foe),
        Opponent => Battle::new(foe, user),
    }
}

fn use_move(b: &mut Battle, side: Side, movement: Move, rolls: &[u8]) -> Result<Turn> {
    for &value in rolls {
        b.roll_in(3, value);
    }
    match side {
        Player => b.turn(movement, SPLASH),
        Opponent => b.turn(SPLASH, movement),
    }
}

// Read the active flag after the first action. It must clear after the second action.
fn check(t: &Turn, side: Side, movement: Move, count: u8) {
    let during = t.after_first.active(side);
    assert_eq!(during.protected(), count > 0 && movement == PROTECT);
    assert_eq!(during.enduring(), count > 0 && movement == ENDURE);
    let after = t.after.active(side);
    assert!(!after.protected());
    assert!(!after.enduring());
    assert_eq!(after.protection_count, count);
}

fn pair(side: Side, first: Move, second: Move, roll: u8, expected: u8) -> Result<()> {
    let mut b = ready(side)?;
    let t = use_move(&mut b, side, first, &[])?;
    check(&t, side, first, 1);
    let t = use_move(&mut b, side, second, &[roll])?;
    check(&t, side, second, expected);
    Ok(())
}

#[test]
fn player_protect_after_protect_succeeds_on_0() -> Result<()> {
    pair(Player, PROTECT, PROTECT, 0, 2)
}

#[test]
fn player_protect_after_protect_fails_on_1() -> Result<()> {
    pair(Player, PROTECT, PROTECT, 1, 0)
}

#[test]
fn player_protect_after_protect_fails_on_2() -> Result<()> {
    pair(Player, PROTECT, PROTECT, 2, 0)
}

#[test]
fn player_endure_after_protect_succeeds_on_0() -> Result<()> {
    pair(Player, PROTECT, ENDURE, 0, 2)
}

#[test]
fn player_endure_after_protect_fails_on_1() -> Result<()> {
    pair(Player, PROTECT, ENDURE, 1, 0)
}

#[test]
fn player_endure_after_protect_fails_on_2() -> Result<()> {
    pair(Player, PROTECT, ENDURE, 2, 0)
}

#[test]
fn player_protect_after_endure_succeeds_on_0() -> Result<()> {
    pair(Player, ENDURE, PROTECT, 0, 2)
}

#[test]
fn player_protect_after_endure_fails_on_1() -> Result<()> {
    pair(Player, ENDURE, PROTECT, 1, 0)
}

#[test]
fn player_protect_after_endure_fails_on_2() -> Result<()> {
    pair(Player, ENDURE, PROTECT, 2, 0)
}

#[test]
fn player_endure_after_endure_succeeds_on_0() -> Result<()> {
    pair(Player, ENDURE, ENDURE, 0, 2)
}

#[test]
fn player_endure_after_endure_fails_on_1() -> Result<()> {
    pair(Player, ENDURE, ENDURE, 1, 0)
}

#[test]
fn player_endure_after_endure_fails_on_2() -> Result<()> {
    pair(Player, ENDURE, ENDURE, 2, 0)
}

#[test]
fn opponent_protect_after_protect_succeeds_on_0() -> Result<()> {
    pair(Opponent, PROTECT, PROTECT, 0, 2)
}

#[test]
fn opponent_protect_after_protect_fails_on_1() -> Result<()> {
    pair(Opponent, PROTECT, PROTECT, 1, 0)
}

#[test]
fn opponent_protect_after_protect_fails_on_2() -> Result<()> {
    pair(Opponent, PROTECT, PROTECT, 2, 0)
}

#[test]
fn opponent_endure_after_protect_succeeds_on_0() -> Result<()> {
    pair(Opponent, PROTECT, ENDURE, 0, 2)
}

#[test]
fn opponent_endure_after_protect_fails_on_1() -> Result<()> {
    pair(Opponent, PROTECT, ENDURE, 1, 0)
}

#[test]
fn opponent_endure_after_protect_fails_on_2() -> Result<()> {
    pair(Opponent, PROTECT, ENDURE, 2, 0)
}

#[test]
fn opponent_protect_after_endure_succeeds_on_0() -> Result<()> {
    pair(Opponent, ENDURE, PROTECT, 0, 2)
}

#[test]
fn opponent_protect_after_endure_fails_on_1() -> Result<()> {
    pair(Opponent, ENDURE, PROTECT, 1, 0)
}

#[test]
fn opponent_protect_after_endure_fails_on_2() -> Result<()> {
    pair(Opponent, ENDURE, PROTECT, 2, 0)
}

#[test]
fn opponent_endure_after_endure_succeeds_on_0() -> Result<()> {
    pair(Opponent, ENDURE, ENDURE, 0, 2)
}

#[test]
fn opponent_endure_after_endure_fails_on_1() -> Result<()> {
    pair(Opponent, ENDURE, ENDURE, 1, 0)
}

#[test]
fn opponent_endure_after_endure_fails_on_2() -> Result<()> {
    pair(Opponent, ENDURE, ENDURE, 2, 0)
}

// Each success adds one test with three possible values. Six tests give a chance of 1 in 729.
fn series(side: Side, movement: Move, prior: u8, last: &[u8], expected: u8) -> Result<()> {
    let mut b = ready(side)?;
    for i in 0..prior {
        let count = usize::from(i.min(6));
        let t = use_move(&mut b, side, movement, &[0; 6][..count])?;
        check(&t, side, movement, (i + 1).min(6));
    }
    let t = use_move(&mut b, side, movement, last)?;
    check(&t, side, movement, expected);
    Ok(())
}

#[test]
fn protect_third_use_succeeds_with_two_zeros() -> Result<()> {
    series(Player, PROTECT, 2, &[0, 0], 3)
}

#[test]
fn protect_third_use_can_fail_on_the_first_roll() -> Result<()> {
    series(Player, PROTECT, 2, &[1], 0)
}

#[test]
fn protect_third_use_can_fail_on_the_second_roll() -> Result<()> {
    series(Player, PROTECT, 2, &[0, 2], 0)
}

#[test]
fn protect_seventh_use_needs_six_zeros() -> Result<()> {
    series(Player, PROTECT, 6, &[0, 0, 0, 0, 0, 0], 6)
}

#[test]
fn protect_seventh_use_can_fail_on_roll_six() -> Result<()> {
    series(Player, PROTECT, 6, &[0, 0, 0, 0, 0, 1], 0)
}

#[test]
fn protect_eighth_use_still_needs_only_six_zeros() -> Result<()> {
    series(Player, PROTECT, 7, &[0, 0, 0, 0, 0, 0], 6)
}

#[test]
fn protect_eighth_use_can_still_fail_on_roll_six() -> Result<()> {
    series(Player, PROTECT, 7, &[0, 0, 0, 0, 0, 2], 0)
}

#[test]
fn endure_third_use_succeeds_with_two_zeros() -> Result<()> {
    series(Opponent, ENDURE, 2, &[0, 0], 3)
}

#[test]
fn endure_third_use_can_fail_on_the_first_roll() -> Result<()> {
    series(Opponent, ENDURE, 2, &[1], 0)
}

#[test]
fn endure_third_use_can_fail_on_the_second_roll() -> Result<()> {
    series(Opponent, ENDURE, 2, &[0, 2], 0)
}

#[test]
fn endure_seventh_use_needs_six_zeros() -> Result<()> {
    series(Opponent, ENDURE, 6, &[0, 0, 0, 0, 0, 0], 6)
}

#[test]
fn endure_seventh_use_can_fail_on_roll_six() -> Result<()> {
    series(Opponent, ENDURE, 6, &[0, 0, 0, 0, 0, 1], 0)
}

#[test]
fn endure_eighth_use_still_needs_only_six_zeros() -> Result<()> {
    series(Opponent, ENDURE, 7, &[0, 0, 0, 0, 0, 0], 6)
}

#[test]
fn endure_eighth_use_can_still_fail_on_roll_six() -> Result<()> {
    series(Opponent, ENDURE, 7, &[0, 0, 0, 0, 0, 2], 0)
}

fn reset(side: Side, first: Move, next: Move, intervening: Move, rolls: &[u8]) -> Result<()> {
    let mut b = ready(side)?;
    use_move(&mut b, side, first, &[])?;
    let middle = use_move(&mut b, side, intervening, rolls)?;
    assert_eq!(middle.after.active(side).protection_count, 0);
    let last = use_move(&mut b, side, next, &[])?;
    check(&last, side, next, 1);
    Ok(())
}

#[test]
fn player_splash_starts_a_new_protect_sequence() -> Result<()> {
    reset(Player, PROTECT, PROTECT, SPLASH, &[])
}

#[test]
fn player_failure_starts_a_new_protect_sequence() -> Result<()> {
    reset(Player, PROTECT, PROTECT, PROTECT, &[1])
}

#[test]
fn player_splash_starts_a_new_endure_sequence() -> Result<()> {
    reset(Player, ENDURE, ENDURE, SPLASH, &[])
}

#[test]
fn player_failure_starts_a_new_endure_sequence() -> Result<()> {
    reset(Player, ENDURE, ENDURE, ENDURE, &[1])
}

#[test]
fn opponent_splash_starts_a_new_protect_sequence() -> Result<()> {
    reset(Opponent, PROTECT, PROTECT, SPLASH, &[])
}

#[test]
fn opponent_failure_starts_a_new_protect_sequence() -> Result<()> {
    reset(Opponent, PROTECT, PROTECT, PROTECT, &[1])
}

#[test]
fn opponent_splash_starts_a_new_endure_sequence() -> Result<()> {
    reset(Opponent, ENDURE, ENDURE, SPLASH, &[])
}

#[test]
fn opponent_failure_starts_a_new_endure_sequence() -> Result<()> {
    reset(Opponent, ENDURE, ENDURE, ENDURE, &[1])
}

fn together(slow: Move, fast: Move) -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [slow]), mon(JOLTEON, [fast]))?;
    let t = b.turn(slow, fast)?;
    assert_eq!(t.first, Opponent);
    check(&t, Opponent, fast, 1);
    assert_eq!(t.after.player.protection_count, 0);
    assert!(!t.after.player.protected());
    assert!(!t.after.player.enduring());
    t.messages.assert_has("But it failed!");
    Ok(())
}

#[test]
fn a_slower_protect_fails_after_protect() -> Result<()> {
    together(PROTECT, PROTECT)
}

#[test]
fn a_slower_protect_fails_after_endure() -> Result<()> {
    together(PROTECT, ENDURE)
}

#[test]
fn a_slower_endure_fails_after_protect() -> Result<()> {
    together(ENDURE, PROTECT)
}

#[test]
fn a_slower_endure_fails_after_endure() -> Result<()> {
    together(ENDURE, ENDURE)
}

#[test]
fn a_switch_clears_the_player_counter() -> Result<()> {
    let mut b = Battle::new(
        [mon(EEVEE, [PROTECT]), mon(PIKACHU, [PROTECT])],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(PROTECT, SPLASH)?;
    let t = b.turn(switch(2), SPLASH)?;
    assert_eq!(t.after.player.protection_count, 0);
    check(&b.turn(PROTECT, SPLASH)?, Player, PROTECT, 1);
    Ok(())
}

#[test]
fn a_switch_clears_the_opponent_counter() -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH]),
        [mon(EEVEE, [ENDURE]), mon(PIKACHU, [ENDURE])],
    )?;
    b.turn(SPLASH, ENDURE)?;
    let t = b.turn(SPLASH, switch(2))?;
    assert_eq!(t.after.opponent.protection_count, 0);
    check(&b.turn(SPLASH, ENDURE)?, Opponent, ENDURE, 1);
    Ok(())
}

#[test]
fn using_a_potion_breaks_the_chain() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [PROTECT]).hp(60), mon(SNORLAX, [SPLASH]))
        .bag([(item::POTION, 1)])
        .start()?;
    b.turn(PROTECT, SPLASH)?;
    let t = b.turn(use_item(item::POTION).on(1), SPLASH)?;
    assert_eq!(t.after.player.protection_count, 0);
    check(&b.turn(PROTECT, SPLASH)?, Player, PROTECT, 1);
    Ok(())
}
