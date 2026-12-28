use pc_test_suite::prelude::*;

fn count(state: &pc_test_suite::State, side: Side, screen: Move) -> u8 {
    let active = state.active(side);
    match screen {
        REFLECT => active.reflect,
        LIGHT_SCREEN => active.light_screen,
        SAFEGUARD => active.safeguard,
        _ => unreachable!(),
    }
}

fn timer(side: Side, screen: Move, held: Item, turn: u8, remaining: u8) -> Result<()> {
    let user = mon(ABRA, [screen, SPLASH]).item(held);
    let target = mon(MAGIKARP, [SPLASH]);
    let mut b = if side == Player {
        Battle::new(user, target)?
    } else {
        Battle::new(target, user)?
    };
    match side {
        Player => b.turn(screen, SPLASH)?,
        Opponent => b.turn(SPLASH, screen)?,
    };
    for _ in 2..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(count(&t.before_residual, side, screen), remaining + 1);
    assert_eq!(count(&t.after, side, screen), remaining);
    let text = match screen {
        REFLECT => "Reflect faded!",
        LIGHT_SCREEN => "Light Screen fell!",
        SAFEGUARD => "Safeguard faded!",
        _ => unreachable!(),
    };
    if remaining == 0 {
        let prefix = if side == Player { "Your" } else { "Foe" };
        t.messages.assert_has(&format!("{prefix} Pokémon's {text}"));
    } else {
        t.messages.assert_absent(text);
    }
    Ok(())
}

#[test]
fn player_reflect_lasts_through_turn_4() -> Result<()> {
    timer(Player, REFLECT, item::NO_ITEM, 4, 1)
}

#[test]
fn player_reflect_ends_after_turn_5() -> Result<()> {
    timer(Player, REFLECT, item::NO_ITEM, 5, 0)
}

#[test]
fn player_reflect_with_clay_lasts_through_turn_7() -> Result<()> {
    timer(Player, REFLECT, item::LIGHT_CLAY, 7, 1)
}

#[test]
fn player_reflect_with_clay_ends_after_turn_8() -> Result<()> {
    timer(Player, REFLECT, item::LIGHT_CLAY, 8, 0)
}

#[test]
fn opponent_reflect_lasts_through_turn_4() -> Result<()> {
    timer(Opponent, REFLECT, item::NO_ITEM, 4, 1)
}

#[test]
fn opponent_reflect_ends_after_turn_5() -> Result<()> {
    timer(Opponent, REFLECT, item::NO_ITEM, 5, 0)
}

#[test]
fn opponent_reflect_with_clay_lasts_through_turn_7() -> Result<()> {
    timer(Opponent, REFLECT, item::LIGHT_CLAY, 7, 1)
}

#[test]
fn opponent_reflect_with_clay_ends_after_turn_8() -> Result<()> {
    timer(Opponent, REFLECT, item::LIGHT_CLAY, 8, 0)
}

#[test]
fn player_light_screen_lasts_through_turn_4() -> Result<()> {
    timer(Player, LIGHT_SCREEN, item::NO_ITEM, 4, 1)
}

#[test]
fn player_light_screen_ends_after_turn_5() -> Result<()> {
    timer(Player, LIGHT_SCREEN, item::NO_ITEM, 5, 0)
}

#[test]
fn player_light_screen_with_clay_lasts_through_turn_7() -> Result<()> {
    timer(Player, LIGHT_SCREEN, item::LIGHT_CLAY, 7, 1)
}

#[test]
fn player_light_screen_with_clay_ends_after_turn_8() -> Result<()> {
    timer(Player, LIGHT_SCREEN, item::LIGHT_CLAY, 8, 0)
}

#[test]
fn opponent_light_screen_lasts_through_turn_4() -> Result<()> {
    timer(Opponent, LIGHT_SCREEN, item::NO_ITEM, 4, 1)
}

#[test]
fn opponent_light_screen_ends_after_turn_5() -> Result<()> {
    timer(Opponent, LIGHT_SCREEN, item::NO_ITEM, 5, 0)
}

#[test]
fn opponent_light_screen_with_clay_lasts_through_turn_7() -> Result<()> {
    timer(Opponent, LIGHT_SCREEN, item::LIGHT_CLAY, 7, 1)
}

#[test]
fn opponent_light_screen_with_clay_ends_after_turn_8() -> Result<()> {
    timer(Opponent, LIGHT_SCREEN, item::LIGHT_CLAY, 8, 0)
}

#[test]
fn player_safeguard_lasts_through_turn_4() -> Result<()> {
    timer(Player, SAFEGUARD, item::NO_ITEM, 4, 1)
}

#[test]
fn player_safeguard_ends_after_turn_5() -> Result<()> {
    timer(Player, SAFEGUARD, item::NO_ITEM, 5, 0)
}

#[test]
fn player_safeguard_with_clay_lasts_through_turn_4() -> Result<()> {
    timer(Player, SAFEGUARD, item::LIGHT_CLAY, 4, 1)
}

#[test]
fn player_safeguard_with_clay_ends_after_turn_5() -> Result<()> {
    timer(Player, SAFEGUARD, item::LIGHT_CLAY, 5, 0)
}

#[test]
fn opponent_safeguard_lasts_through_turn_4() -> Result<()> {
    timer(Opponent, SAFEGUARD, item::NO_ITEM, 4, 1)
}

#[test]
fn opponent_safeguard_ends_after_turn_5() -> Result<()> {
    timer(Opponent, SAFEGUARD, item::NO_ITEM, 5, 0)
}

#[test]
fn opponent_safeguard_with_clay_lasts_through_turn_4() -> Result<()> {
    timer(Opponent, SAFEGUARD, item::LIGHT_CLAY, 4, 1)
}

#[test]
fn opponent_safeguard_with_clay_ends_after_turn_5() -> Result<()> {
    timer(Opponent, SAFEGUARD, item::LIGHT_CLAY, 5, 0)
}

fn repeat(screen: Move, turn: u8, expected: u8) -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [screen, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(screen, SPLASH)?;
    for _ in 2..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(screen, SPLASH)?;
    assert_eq!(count(&t.after, Player, screen), expected);
    Ok(())
}

#[test]
fn repetition_cannot_extend_reflect_on_turn_five() -> Result<()> {
    repeat(REFLECT, 5, 0)
}

#[test]
fn the_user_can_replace_reflect_on_turn_six() -> Result<()> {
    repeat(REFLECT, 6, 4)
}

#[test]
fn repetition_cannot_extend_light_screen_on_turn_five() -> Result<()> {
    repeat(LIGHT_SCREEN, 5, 0)
}

#[test]
fn the_user_can_replace_light_screen_on_turn_six() -> Result<()> {
    repeat(LIGHT_SCREEN, 6, 4)
}

#[test]
fn repetition_cannot_extend_safeguard_on_turn_five() -> Result<()> {
    repeat(SAFEGUARD, 5, 0)
}

#[test]
fn the_user_can_replace_safeguard_on_turn_six() -> Result<()> {
    repeat(SAFEGUARD, 6, 4)
}

fn both(first: Move, second: Move) -> Result<()> {
    let mut b = Battle::new(
        mon(ABRA, [REFLECT, LIGHT_SCREEN, SPLASH]),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(first, SPLASH)?;
    b.turn(second, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(count(b.state(), Player, first), 0);
    assert_eq!(count(b.state(), Player, second), 1);
    Ok(())
}

#[test]
fn reflect_can_end_before_light_screen() -> Result<()> {
    both(REFLECT, LIGHT_SCREEN)
}

#[test]
fn light_screen_can_end_before_reflect() -> Result<()> {
    both(LIGHT_SCREEN, REFLECT)
}

fn room(turn: u8) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [TRICK_ROOM, SPLASH]), mon(JOLTEON, [SPLASH]))?;
    b.turn(TRICK_ROOM, SPLASH)?;
    for _ in 1..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    Ok(b)
}

#[test]
fn trick_room_still_reverses_speed_on_turn_five() -> Result<()> {
    let mut b = room(4)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn normal_speed_order_returns_on_turn_six() -> Result<()> {
    let mut b = room(5)?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.first, Opponent);
    Ok(())
}

#[test]
fn the_game_announces_the_end_of_trick_room() -> Result<()> {
    let b = room(5)?;
    b.messages()
        .assert_order(&["The twisted dimensions", "returned to normal!"]);
    Ok(())
}

#[test]
fn trick_room_has_no_end_message_on_turn_four() -> Result<()> {
    let b = room(4)?;
    b.messages().assert_absent("returned to normal!");
    Ok(())
}
