use pc_test_suite::prelude::*;

fn tied() -> Result<Battle> {
    Battle::new(
        mon(MEW, [SPLASH, TRICK_ROOM, QUICK_ATTACK]),
        mon(MEW, [SPLASH, QUICK_ATTACK]),
    )
}

fn tie(room: bool, action: Move, roll: u8, first: Side) -> Result<()> {
    let mut b = tied()?;
    if room {
        b.turn(TRICK_ROOM, SPLASH)?;
    }
    let t = b.speed_tie_roll(roll).turn(action, action)?;
    assert_eq!(t.order.unwrap().tie_roll, Some(roll));
    assert_eq!(t.first, first);
    Ok(())
}

#[test]
fn normal_order_splash_even_roll_favors_opponent() -> Result<()> {
    tie(false, SPLASH, 254, Opponent)
}

#[test]
fn normal_order_splash_odd_roll_favors_player() -> Result<()> {
    tie(false, SPLASH, 255, Player)
}

#[test]
fn normal_order_quick_attack_even_roll_favors_opponent() -> Result<()> {
    tie(false, QUICK_ATTACK, 254, Opponent)
}

#[test]
fn normal_order_quick_attack_odd_roll_favors_player() -> Result<()> {
    tie(false, QUICK_ATTACK, 255, Player)
}

#[test]
fn trick_room_splash_even_roll_favors_opponent() -> Result<()> {
    tie(true, SPLASH, 254, Opponent)
}

#[test]
fn trick_room_splash_odd_roll_favors_player() -> Result<()> {
    tie(true, SPLASH, 255, Player)
}

#[test]
fn trick_room_quick_attack_even_roll_favors_opponent() -> Result<()> {
    tie(true, QUICK_ATTACK, 254, Opponent)
}

#[test]
fn trick_room_quick_attack_odd_roll_favors_player() -> Result<()> {
    tie(true, QUICK_ATTACK, 255, Player)
}

#[test]
fn player_priority_overrides_a_speed_tie_that_favors_the_opponent() -> Result<()> {
    let mut b = tied()?;
    let t = b.speed_tie_roll(0).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.order.unwrap().tie_roll, Some(0));
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn opponent_priority_overrides_a_speed_tie_that_favors_the_player() -> Result<()> {
    let mut b = tied()?;
    let t = b.speed_tie_roll(1).turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(t.order.unwrap().tie_roll, Some(1));
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn equal_priority_can_use_a_natural_speed_tie() -> Result<()> {
    let mut b = tied()?;
    let t = b.turn(QUICK_ATTACK, QUICK_ATTACK)?;
    let roll = t.order.unwrap().tie_roll.unwrap();
    assert_eq!(t.first, if roll % 2 == 1 { Player } else { Opponent });
    Ok(())
}

#[test]
fn unequal_speed_skips_the_tie() -> Result<()> {
    let mut b = Battle::new(mon(JOLTEON, [SPLASH]), mon(MEW, [SPLASH]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().tie_roll, None);
    Ok(())
}

#[test]
fn a_recorded_speed_tie_can_be_replayed() -> Result<()> {
    let mut b = tied()?;
    let t = b.turn(SPLASH, SPLASH)?;
    let mut replay = tied()?;
    let next = replay
        .speed_tie_roll(t.order.unwrap().tie_roll.unwrap())
        .turn(SPLASH, SPLASH)?;
    assert_eq!(next.first, t.first);
    Ok(())
}

#[test]
fn an_active_quick_claw_skips_the_tie() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH]).item(item::QUICK_CLAW),
        mon(MEW, [SPLASH]),
    )?;
    let t = b.roll_in(100, 19).turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().tie_roll, None);
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn an_inactive_quick_claw_permits_a_tie() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH]).item(item::QUICK_CLAW),
        mon(MEW, [SPLASH]),
    )?;
    let t = b.roll_in(100, 20).speed_tie_roll(0).turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().tie_roll, Some(0));
    assert_eq!(t.first, Opponent);
    Ok(())
}
