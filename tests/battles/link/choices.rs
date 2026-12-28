use super::*;

fn slot(side: Side, movement: Move, slot: u8) -> Result<()> {
    let mut b = ready()?;
    let reply = if slot == 1 { DEFENSE_CURL } else { SPLASH };
    let t = play(&mut b, side, movement, reply)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.exchanges.len(), 1);
    assert_eq!(remote.exchanges.len(), 1);
    assert_eq!(local.exchanges[0].sent, LinkAction::Move(slot));
    assert_eq!(remote.exchanges[0].received, LinkAction::Move(slot));
    assert_eq!(
        remote.after.opponent.pp(movement),
        local.before.player.pp(movement) - 1
    );
    Ok(())
}

both_sides!(splash_uses_the_first_move_slot, slot(SPLASH, 1));
both_sides!(tackle_uses_the_second_move_slot, slot(TACKLE, 2));
both_sides!(defense_curl_uses_the_third_move_slot, slot(DEFENSE_CURL, 3));
both_sides!(
    quick_attack_uses_the_fourth_move_slot,
    slot(QUICK_ATTACK, 4)
);

fn packet(side: Side, movement: Move, code: u8) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let (a, z) = match side {
        Player => (code, 0x80),
        Opponent => (0x80, code),
    };
    assert!(
        t.bytes
            .iter()
            .any(|v| v.player == a && v.opponent == Some(z))
    );
    Ok(())
}

both_sides!(
    move_two_sends_the_battle_header_and_one,
    packet(TACKLE, 0x81)
);
both_sides!(
    move_four_sends_the_battle_header_and_three,
    packet(QUICK_ATTACK, 0x83)
);

fn mapping(side: Side, a: Move, c: Move, slot: u8) -> Result<()> {
    let mut b = start(
        side,
        mon(RAICHU, [TACKLE, SPLASH]),
        mon(SNORLAX, [SPLASH, TACKLE]),
    )?;
    let t = play(&mut b, side, a, c)?;
    let view = t.view(side);
    assert_eq!(
        view.exchanges[0],
        LinkExchange {
            sent: LinkAction::Move(slot),
            received: LinkAction::Move(slot)
        }
    );
    assert_eq!(view.hits.len(), 1);
    assert_eq!(
        view.hits[0].user,
        if a == TACKLE { Player } else { Opponent }
    );
    Ok(())
}

both_sides!(
    the_first_slot_can_mean_tackle_or_splash,
    mapping(TACKLE, SPLASH, 1)
);
both_sides!(
    the_second_slot_can_mean_splash_or_tackle,
    mapping(SPLASH, TACKLE, 2)
);

fn struggle(side: Side, pp: u8, movement: Move, code: LinkAction) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE]).pp(TACKLE, pp), wall())?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let remote = t.view(side.other());
    assert_eq!(remote.exchanges[0].received, code);
    assert_eq!(remote.hits[0].movement, movement);
    Ok(())
}

both_sides!(
    zero_pp_sends_struggle,
    struggle(0, STRUGGLE, LinkAction::Struggle)
);
both_sides!(
    one_pp_sends_the_selected_move,
    struggle(1, TACKLE, LinkAction::Move(1))
);

fn allowed(side: Side, choice: Action, valid: bool) -> Result<()> {
    let b = ready()?;
    assert_eq!(b.check_action(side, choice).is_ok(), valid);
    Ok(())
}

both_sides!(a_local_move_is_available, allowed(TACKLE.into(), true));
both_sides!(
    an_unknown_move_is_invalid,
    allowed(EARTHQUAKE.into(), false)
);
both_sides!(a_human_player_can_forfeit, allowed(Forfeit, true));
both_sides!(a_human_player_cannot_use_auto, allowed(Auto, false));
both_sides!(
    the_bag_is_unavailable,
    allowed(use_item(item::POTION).on(1).into(), false)
);
both_sides!(a_reserve_can_enter, allowed(switch(2), true));
both_sides!(
    the_active_slot_cannot_enter_again,
    allowed(switch(1), false)
);
both_sides!(a_seventh_slot_cannot_enter, allowed(switch(7), false));
