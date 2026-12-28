use super::*;

fn duration(side: Side, movement: Move, roll: u8, turns: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH, movement]))?;
    b.accuracy_roll(side.other(), 0).rolls([roll]);
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    t.messages.assert_contains("became confused!");
    assert_eq!(t.after.active(side).confusion_turns, turns + 1);
    for left in (1..=turns).rev() {
        b.roll_in(3, 1);
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        t.messages.assert_contains("is confused!");
        assert_eq!(t.after.active(side).confusion_turns, left);
    }
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    t.messages
        .assert_order(&["confused no more!", "used Splash!"]);
    assert!(!t.after.active(side).confused());
    assert_eq!(t.after.active(side).confusion_turns, 0);
    Ok(())
}

fn repeat(side: Side, first: Move, second: Move) -> Result<()> {
    let other = mon(SNORLAX, [SPLASH, CONFUSE_RAY, SWEET_KISS]);
    let mut b = battle(side, mon(MEW, [SPLASH]), other)?;
    b.accuracy_roll(side.other(), 0).rolls([3]);
    let first_turn = play(&mut b, side, SPLASH, first)?;
    assert_eq!(first_turn.after.active(side).confusion_turns, 5);
    b.roll_in(3, 2);
    if second != SPLASH {
        b.accuracy_roll(side.other(), 0);
    }
    let t = play(&mut b, side, SPLASH, second)?;
    assert_eq!(t.after.active(side).confusion_turns, 4);
    assert_eq!(t.messages.contains("already confused!"), second != SPLASH);
    Ok(())
}

both_sides!(confuse_ray_lasts_1_turn, duration(CONFUSE_RAY, 0, 1));
both_sides!(confuse_ray_lasts_2_turns, duration(CONFUSE_RAY, 1, 2));
both_sides!(confuse_ray_lasts_3_turns, duration(CONFUSE_RAY, 2, 3));
both_sides!(confuse_ray_lasts_4_turns, duration(CONFUSE_RAY, 3, 4));
both_sides!(supersonic_lasts_1_turn, duration(SUPERSONIC, 0, 1));
both_sides!(supersonic_lasts_2_turns, duration(SUPERSONIC, 1, 2));
both_sides!(supersonic_lasts_3_turns, duration(SUPERSONIC, 2, 3));
both_sides!(supersonic_lasts_4_turns, duration(SUPERSONIC, 3, 4));
both_sides!(sweet_kiss_lasts_1_turn, duration(SWEET_KISS, 0, 1));
both_sides!(sweet_kiss_lasts_2_turns, duration(SWEET_KISS, 1, 2));
both_sides!(sweet_kiss_lasts_3_turns, duration(SWEET_KISS, 2, 3));
both_sides!(sweet_kiss_lasts_4_turns, duration(SWEET_KISS, 3, 4));
both_sides!(swagger_lasts_1_turn, duration(SWAGGER, 0, 1));
both_sides!(swagger_lasts_2_turns, duration(SWAGGER, 1, 2));
both_sides!(swagger_lasts_3_turns, duration(SWAGGER, 2, 3));
both_sides!(swagger_lasts_4_turns, duration(SWAGGER, 3, 4));
both_sides!(
    a_second_ray_does_not_reset_the_timer,
    repeat(CONFUSE_RAY, CONFUSE_RAY)
);
both_sides!(
    sweet_kiss_cannot_renew_confuse_ray,
    repeat(CONFUSE_RAY, SWEET_KISS)
);
both_sides!(
    confuse_ray_cannot_renew_sweet_kiss,
    repeat(SWEET_KISS, CONFUSE_RAY)
);
both_sides!(
    the_timer_decreases_after_splash,
    repeat(CONFUSE_RAY, SPLASH)
);

fn confusion(roll: u8) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, SWORDS_DANCE]),
        mon(SNORLAX, [CONFUSE_RAY, SPLASH]),
    )?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    let t = b.roll_in(3, roll).turn(SWORDS_DANCE, SPLASH)?;
    Ok((b, t))
}

#[test]
fn a_confused_user_can_hit_itself() -> Result<()> {
    let (_b, t) = confusion(0)?;
    assert!(t.after.player.hp < t.before.player.hp);
    Ok(())
}

#[test]
fn other_confusion_rolls_cause_no_damage() -> Result<()> {
    for roll in [1, 2] {
        let (_b, t) = confusion(roll)?;
        assert_eq!(t.after.player.hp, t.before.player.hp);
    }
    Ok(())
}

#[test]
fn a_hit_from_confusion_costs_no_pp() -> Result<()> {
    let (_b, t) = confusion(0)?;
    assert_eq!(
        t.after.player.pp(SWORDS_DANCE),
        t.before.player.pp(SWORDS_DANCE)
    );
    Ok(())
}

#[test]
fn a_successful_move_costs_pp_despite_confusion() -> Result<()> {
    let (_b, t) = confusion(1)?;
    assert_eq!(
        t.after.player.pp(SWORDS_DANCE),
        t.before.player.pp(SWORDS_DANCE) - 1
    );
    Ok(())
}

#[test]
fn a_hit_from_confusion_prevents_the_selected_move() -> Result<()> {
    let (b, _) = confusion(0)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_selected_move_can_succeed_despite_confusion() -> Result<()> {
    let (b, _) = confusion(2)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}
