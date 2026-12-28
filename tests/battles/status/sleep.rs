use super::*;
use ability::{EARLY_BIRD, RUN_AWAY};

fn duration(side: Side, movement: Move, ability: Ability, roll: u8, blocked: u8) -> Result<()> {
    let user = mon(DODRIO, [SPLASH, SWORDS_DANCE]).ability(ability);
    let other = mon(MACHOP, [movement, SPLASH]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, other)?;
    b.roll_in(3, roll);
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).status, Status::Sleep(roll + 2));
    t.messages.assert_contains("fell asleep!");
    check_wake(&mut b, side, blocked)
}

fn check_wake(b: &mut Battle, side: Side, blocked: u8) -> Result<()> {
    for _ in 0..blocked {
        let t = play(b, side, SWORDS_DANCE, SPLASH)?;
        let user = t.after.active(side);
        t.messages.assert_contains("is fast asleep!");
        assert_eq!(
            user.pp(SWORDS_DANCE),
            t.before.active(side).pp(SWORDS_DANCE)
        );
        assert_eq!(user.stage(Attack), 0);
    }
    let t = play(b, side, SWORDS_DANCE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.status, Status::Healthy);
    assert_eq!(user.stage(Attack), 2);
    assert_eq!(
        user.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - 1
    );
    t.messages.assert_order(&["woke up!", "used Swords Dance!"]);
    Ok(())
}

fn rest(side: Side, ability: Ability, blocked: u8) -> Result<()> {
    let user = mon(DODRIO, [REST, SWORDS_DANCE]).ability(ability).hp(50);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    let t = play(&mut b, side, REST, SPLASH)?;
    assert_eq!(t.after.active(side).status, Status::Sleep(3));
    check_wake(&mut b, side, blocked)
}

fn bench(side: Side, ability: Ability, left: u8) -> Result<()> {
    let user = mon(DODRIO, [SPLASH])
        .ability(ability)
        .status(Status::Sleep(4));
    let mut b = battle(side, [user, mon(EEVEE, [SPLASH])], mon(MAGIKARP, [SPLASH]))?;
    play(&mut b, side, SPLASH, SPLASH)?;
    play(&mut b, side, switch(2), SPLASH)?;
    play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(b.party(side, 1)?.status, Status::Sleep(left));
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.after.active(side).status, Status::Sleep(left));
    Ok(())
}

both_sides!(
    sing_roll_0_without_early_bird_blocks_1_turn,
    duration(SING, RUN_AWAY, 0, 1)
);
both_sides!(
    sing_roll_0_early_bird_blocks_0_turns,
    duration(SING, EARLY_BIRD, 0, 0)
);
both_sides!(
    sing_roll_1_without_early_bird_blocks_2_turns,
    duration(SING, RUN_AWAY, 1, 2)
);
both_sides!(
    sing_roll_1_early_bird_blocks_1_turn,
    duration(SING, EARLY_BIRD, 1, 1)
);
both_sides!(
    sing_roll_2_without_early_bird_blocks_3_turns,
    duration(SING, RUN_AWAY, 2, 3)
);
both_sides!(
    sing_roll_2_early_bird_blocks_1_turn,
    duration(SING, EARLY_BIRD, 2, 1)
);
both_sides!(
    sleep_powder_roll_0_without_early_bird_blocks_1_turn,
    duration(SLEEP_POWDER, RUN_AWAY, 0, 1)
);
both_sides!(
    sleep_powder_roll_0_early_bird_blocks_0_turns,
    duration(SLEEP_POWDER, EARLY_BIRD, 0, 0)
);
both_sides!(
    sleep_powder_roll_1_without_early_bird_blocks_2_turns,
    duration(SLEEP_POWDER, RUN_AWAY, 1, 2)
);
both_sides!(
    sleep_powder_roll_1_early_bird_blocks_1_turn,
    duration(SLEEP_POWDER, EARLY_BIRD, 1, 1)
);
both_sides!(
    sleep_powder_roll_2_without_early_bird_blocks_3_turns,
    duration(SLEEP_POWDER, RUN_AWAY, 2, 3)
);
both_sides!(
    sleep_powder_roll_2_early_bird_blocks_1_turn,
    duration(SLEEP_POWDER, EARLY_BIRD, 2, 1)
);
both_sides!(
    hypnosis_roll_0_without_early_bird_blocks_1_turn,
    duration(HYPNOSIS, RUN_AWAY, 0, 1)
);
both_sides!(
    hypnosis_roll_0_early_bird_blocks_0_turns,
    duration(HYPNOSIS, EARLY_BIRD, 0, 0)
);
both_sides!(
    hypnosis_roll_1_without_early_bird_blocks_2_turns,
    duration(HYPNOSIS, RUN_AWAY, 1, 2)
);
both_sides!(
    hypnosis_roll_1_early_bird_blocks_1_turn,
    duration(HYPNOSIS, EARLY_BIRD, 1, 1)
);
both_sides!(
    hypnosis_roll_2_without_early_bird_blocks_3_turns,
    duration(HYPNOSIS, RUN_AWAY, 2, 3)
);
both_sides!(
    hypnosis_roll_2_early_bird_blocks_1_turn,
    duration(HYPNOSIS, EARLY_BIRD, 2, 1)
);
both_sides!(
    spore_roll_0_without_early_bird_blocks_1_turn,
    duration(SPORE, RUN_AWAY, 0, 1)
);
both_sides!(
    spore_roll_0_early_bird_blocks_0_turns,
    duration(SPORE, EARLY_BIRD, 0, 0)
);
both_sides!(
    spore_roll_1_without_early_bird_blocks_2_turns,
    duration(SPORE, RUN_AWAY, 1, 2)
);
both_sides!(
    spore_roll_1_early_bird_blocks_1_turn,
    duration(SPORE, EARLY_BIRD, 1, 1)
);
both_sides!(
    spore_roll_2_without_early_bird_blocks_3_turns,
    duration(SPORE, RUN_AWAY, 2, 3)
);
both_sides!(
    spore_roll_2_early_bird_blocks_1_turn,
    duration(SPORE, EARLY_BIRD, 2, 1)
);
both_sides!(rest_blocks_two_turns, rest(RUN_AWAY, 2));
both_sides!(early_bird_reduces_rest_to_one_turn, rest(EARLY_BIRD, 1));
both_sides!(bench_keeps_three_sleep_ticks, bench(RUN_AWAY, 3));
both_sides!(bench_keeps_two_ticks_after_early_bird, bench(EARLY_BIRD, 2));

#[test]
fn sleeping_user_does_not_spend_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).status(Status::Sleep(3)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(TACKLE);
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().pp(TACKLE), before);
    Ok(())
}

#[test]
fn sleep_counter_expires_on_last_tick() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Sleep(1)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

fn sleep(turns: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Sleep(turns)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    Ok(b)
}

#[test]
fn sleep_blocks_the_selected_move() -> Result<()> {
    let b = sleep(2)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_user_can_move_on_the_turn_it_wakes_up() -> Result<()> {
    let b = sleep(1)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn sleep_decreases_by_one_turn() -> Result<()> {
    let b = sleep(2)?;
    assert_eq!(b.player().status, Status::Sleep(1));
    Ok(())
}

#[test]
fn the_user_spends_pp_on_the_turn_it_wakes_up() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).status(Status::Sleep(1)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(TACKLE);
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().pp(TACKLE), before - 1);
    Ok(())
}
