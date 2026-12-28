mod announcements;
mod armor_tail;
mod custap;
mod held;
mod prankster;
mod soundproof;
mod switches;
mod tiers;
mod ties;

use pc_test_suite::prelude::*;

fn tie(choice: u8, first: Side) -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.player().speed, b.opponent().speed);
    let t = b.speed_tie_roll(choice).turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.unwrap().tie_roll, Some(choice));
    assert_eq!(t.first, first);
    Ok(())
}

#[test]
fn the_player_can_win_a_speed_tie() -> Result<()> {
    tie(1, Player)
}

#[test]
fn the_opponent_can_win_a_speed_tie() -> Result<()> {
    tie(0, Opponent)
}

fn priority(room: bool, player: Move, opponent: Move, first: Side) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [TRICK_ROOM, QUICK_ATTACK, SPLASH]),
        mon(SNORLAX, [QUICK_ATTACK, SPLASH]),
    )?;
    assert!(b.player().speed > b.opponent().speed);
    if room {
        b.turn(TRICK_ROOM, SPLASH)?;
        assert!(b.state().trick_room > 0);
    }
    assert_eq!(b.turn(player, opponent)?.first, first);
    Ok(())
}

#[test]
fn higher_speed_breaks_a_priority_tie() -> Result<()> {
    priority(false, QUICK_ATTACK, QUICK_ATTACK, Player)
}

#[test]
fn trick_room_reverses_a_priority_tie() -> Result<()> {
    priority(true, QUICK_ATTACK, QUICK_ATTACK, Opponent)
}

#[test]
fn trick_room_preserves_higher_priority() -> Result<()> {
    priority(true, QUICK_ATTACK, SPLASH, Player)
}

#[test]
fn trick_room_reverses_ordinary_moves() -> Result<()> {
    priority(true, SPLASH, SPLASH, Opponent)
}

#[test]
fn an_opponent_with_higher_priority_can_move_first() -> Result<()> {
    priority(false, SPLASH, QUICK_ATTACK, Opponent)
}

#[test]
fn ordinary_moves_follow_speed() -> Result<()> {
    priority(false, SPLASH, SPLASH, Player)
}

fn speed(status: Status, first: Side) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]).status(status), mon(EEVEE, [SPLASH]))?;
    assert!(b.player().speed > b.opponent().speed);
    assert!(b.player().speed / 2 < b.opponent().speed);
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, first);
    Ok(())
}

#[test]
fn paralysis_delays_the_faster_player() -> Result<()> {
    speed(Status::Paralysis, Opponent)
}

#[test]
fn burn_preserves_speed_order() -> Result<()> {
    speed(Status::Burn, Player)
}

fn agility(previous: Move, first: Side) -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [AGILITY, SPLASH]), mon(MEW, [SPLASH]))?;
    assert_eq!(b.turn(previous, SPLASH)?.first, Opponent);
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, first);
    Ok(())
}

#[test]
fn agility_changes_the_next_turn() -> Result<()> {
    agility(AGILITY, Player)
}

#[test]
fn the_faster_opponent_keeps_the_lead_without_agility() -> Result<()> {
    agility(SPLASH, Opponent)
}

fn switch_order(action: Action, first: Side) -> Result<()> {
    let mut b = Battle::new(
        [mon(SNORLAX, [SPLASH]), mon(MEW, [SPLASH])],
        mon(EEVEE, [QUICK_ATTACK]),
    )?;
    assert_eq!(b.turn(action, QUICK_ATTACK)?.first, first);
    Ok(())
}

#[test]
fn a_switch_precedes_quick_attack() -> Result<()> {
    switch_order(switch(2), Player)
}

#[test]
fn an_ordinary_move_follows_quick_attack() -> Result<()> {
    switch_order(SPLASH.into(), Opponent)
}

fn both_switch(
    player: pc_test_suite::Species,
    opponent: pc_test_suite::Species,
    faster: Side,
    slower: Side,
) -> Result<()> {
    let mut b = Battle::new(
        [mon(player, [SPLASH]), mon(SQUIRTLE, [SPLASH])],
        [mon(opponent, [SPLASH]), mon(MAGIKARP, [SPLASH])],
    )?;
    let t = b.turn(switch(2), switch(2))?;
    assert_eq!(t.after_first.active(faster).slot, 2);
    assert_eq!(t.after_first.active(slower).slot, 1);
    assert_eq!(t.after.active(slower).slot, 2);
    Ok(())
}

#[test]
fn the_faster_player_switches_first() -> Result<()> {
    both_switch(MEW, EEVEE, Player, Opponent)
}

#[test]
fn the_faster_opponent_switches_first() -> Result<()> {
    both_switch(EEVEE, MEW, Opponent, Player)
}
