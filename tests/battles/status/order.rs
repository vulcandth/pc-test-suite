use super::*;
use Status::{Freeze, Healthy, Paralysis, Sleep};

fn slowed(side: Side, first: Move) -> Result<Battle> {
    let user = mon(DODRIO, [SPLASH, SWORDS_DANCE])
        .ability(ability::RUN_AWAY)
        .status(Paralysis);
    let other = mon(SNORLAX, [SPLASH, first]).level(20).female(true);
    let mut b = battle(side, user, other)?;
    b.rolls([64]);
    if first == CONFUSE_RAY {
        b.accuracy_roll(side.other(), 0).rolls([3]);
    }
    let t = play(&mut b, side, SPLASH, first)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).attracted(), first == ATTRACT);
    assert_eq!(t.after.active(side).confused(), first == CONFUSE_RAY);
    Ok(b)
}

fn confusion(side: Side, roll: u8, paralysis: u8, stage: i8) -> Result<()> {
    let mut b = slowed(side, CONFUSE_RAY)?;
    b.roll_in(3, roll).optional_rolls([paralysis]);
    let t = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.messages.contains("It hurt itself"), roll == 0);
    assert_eq!(
        t.messages.contains("fully paralyzed!"),
        roll != 0 && paralysis < 64
    );
    assert_eq!(t.optional_rolls.len(), usize::from(roll != 0));
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}

fn attraction(side: Side, love: u8, paralysis: u8, stage: i8) -> Result<()> {
    let mut b = slowed(side, ATTRACT)?;
    b.optional_rolls([love, paralysis]);
    let t = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.messages.contains("infatuation kept"), love < 128);
    assert_eq!(
        t.messages.contains("fully paralyzed!"),
        love >= 128 && paralysis < 64
    );
    assert_eq!(t.optional_rolls.len(), if love < 128 { 1 } else { 2 });
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}

fn both(side: Side, confusion: u8, love: u8, stage: i8) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, SWORDS_DANCE]);
    let other = mon(SNORLAX, [ATTRACT, CONFUSE_RAY, SPLASH]).female(true);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, ATTRACT)?;
    b.accuracy_roll(side.other(), 0).rolls([128, 3]);
    play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    b.roll_in(3, confusion).optional_rolls([love]);
    let t = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert!(t.before.active(side).attracted());
    assert!(t.before.active(side).confused());
    assert_eq!(t.messages.contains("It hurt itself"), confusion == 0);
    assert_eq!(t.messages.contains("is in love with"), confusion != 0);
    assert_eq!(t.optional_rolls.len(), usize::from(confusion != 0));
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}

// The Generation II flinch rule distinguishes an item from a move.
fn flinch(
    side: Side,
    attack: Move,
    roll: u8,
    status: Status,
    left: Status,
    flinched: bool,
) -> Result<()> {
    let held = if attack == TACKLE {
        item::KINGS_ROCK
    } else {
        item::NO_ITEM
    };
    let user = mon(EEVEE, [SWORDS_DANCE]).status(status);
    let other = mon(RAICHU, [attack])
        .level(35)
        .ability(ability::NO_GUARD)
        .item(held);
    let mut b = battle(side, user, other)?;
    b.roll_in(100, roll);
    if status == Freeze && !flinched {
        b.roll_in(5, 1);
    }
    if status == Paralysis {
        b.optional_rolls([63]);
    }
    let t = play(&mut b, side, SWORDS_DANCE, attack)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.messages.contains("flinched!"), flinched);
    assert_eq!(t.after.active(side).status, left);
    if status == Paralysis {
        assert_eq!(t.optional_rolls.is_empty(), flinched);
        assert_eq!(t.messages.contains("fully paralyzed!"), !flinched);
    }
    let acted = !flinched && left == Healthy;
    assert_eq!(
        t.after.active(side).stage(Attack),
        if acted { 2 } else { 0 }
    );
    Ok(())
}

fn flinch_confused(side: Side, chance: u8, left: u8) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, SWORDS_DANCE]);
    let other = mon(RAICHU, [CONFUSE_RAY, HEADBUTT])
        .level(35)
        .ability(ability::NO_GUARD);
    let mut b = battle(side, user, other)?;
    b.rolls([3]).roll_in(3, 2);
    play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    b.roll_in(100, chance);
    if chance == 30 {
        b.roll_in(3, 0);
    }
    let t = play(&mut b, side, SWORDS_DANCE, HEADBUTT)?;
    assert_eq!(t.before.active(side).confusion_turns, 4);
    assert_eq!(t.after.active(side).confusion_turns, left);
    assert_eq!(t.messages.contains("It hurt itself"), chance == 30);
    Ok(())
}

both_sides!(self_hit_skips_paralysis, confusion(0, 63, 0));
both_sides!(
    paralysis_after_a_successful_confusion_check,
    confusion(1, 63, 0)
);
both_sides!(
    both_confusion_and_paralysis_permit_a_move,
    confusion(2, 64, 2)
);
both_sides!(attraction_skips_paralysis, attraction(127, 63, 0));
both_sides!(
    paralysis_after_a_successful_attraction_check,
    attraction(128, 63, 0)
);
both_sides!(
    both_attraction_and_paralysis_permit_a_move,
    attraction(128, 64, 2)
);
both_sides!(self_hit_skips_attraction, both(0, 127, 0));
both_sides!(
    attraction_after_a_successful_confusion_check,
    both(1, 127, 0)
);
both_sides!(both_confusion_and_attraction_permit_a_move, both(2, 128, 2));
both_sides!(flinch_stops_the_confusion_timer, flinch_confused(29, 4));
both_sides!(no_flinch_allows_the_self_hit, flinch_confused(30, 3));
both_sides!(
    kings_rock_on_9_with_a_healthy_target,
    flinch(TACKLE, 9, Healthy, Healthy, true)
);
both_sides!(
    kings_rock_on_10_with_a_healthy_target,
    flinch(TACKLE, 10, Healthy, Healthy, false)
);
both_sides!(
    kings_rock_on_9_with_paralysis,
    flinch(TACKLE, 9, Paralysis, Paralysis, true)
);
both_sides!(
    kings_rock_on_10_with_paralysis,
    flinch(TACKLE, 10, Paralysis, Paralysis, false)
);
both_sides!(
    kings_rock_on_9_with_sleep,
    flinch(TACKLE, 9, Sleep(3), Sleep(3), true)
);
both_sides!(
    kings_rock_on_10_with_sleep,
    flinch(TACKLE, 10, Sleep(3), Sleep(2), false)
);
both_sides!(
    kings_rock_on_9_with_the_wake_turn,
    flinch(TACKLE, 9, Sleep(1), Sleep(1), true)
);
both_sides!(
    kings_rock_on_10_with_the_wake_turn,
    flinch(TACKLE, 10, Sleep(1), Healthy, false)
);
both_sides!(
    kings_rock_on_9_with_freeze,
    flinch(TACKLE, 9, Freeze, Freeze, true)
);
both_sides!(
    kings_rock_on_10_with_freeze,
    flinch(TACKLE, 10, Freeze, Freeze, false)
);
both_sides!(
    headbutt_on_29_with_a_healthy_target,
    flinch(HEADBUTT, 29, Healthy, Healthy, true)
);
both_sides!(
    headbutt_on_30_with_a_healthy_target,
    flinch(HEADBUTT, 30, Healthy, Healthy, false)
);
both_sides!(
    headbutt_on_29_with_paralysis,
    flinch(HEADBUTT, 29, Paralysis, Paralysis, true)
);
both_sides!(
    headbutt_on_30_with_paralysis,
    flinch(HEADBUTT, 30, Paralysis, Paralysis, false)
);
both_sides!(
    headbutt_on_29_with_sleep,
    flinch(HEADBUTT, 29, Sleep(3), Sleep(2), false)
);
both_sides!(
    headbutt_on_30_with_sleep,
    flinch(HEADBUTT, 30, Sleep(3), Sleep(2), false)
);
both_sides!(
    headbutt_on_29_with_the_wake_turn,
    flinch(HEADBUTT, 29, Sleep(1), Healthy, false)
);
both_sides!(
    headbutt_on_30_with_the_wake_turn,
    flinch(HEADBUTT, 30, Sleep(1), Healthy, false)
);
both_sides!(
    headbutt_on_29_with_freeze,
    flinch(HEADBUTT, 29, Freeze, Freeze, false)
);
both_sides!(
    headbutt_on_30_with_freeze,
    flinch(HEADBUTT, 30, Freeze, Freeze, false)
);
