use super::*;

fn withdraw(side: Side, slot: u8) -> Result<()> {
    let mut b = ready()?;
    let member = b.party(side, Player, slot)?;
    let t = play(&mut b, side, switch(slot), SPLASH)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.exchanges[0].sent, LinkAction::Switch(slot));
    assert_eq!(remote.exchanges[0].received, LinkAction::Switch(slot));
    assert_eq!(remote.after.opponent.slot, slot);
    assert_eq!(remote.after.opponent.species, member.species);
    Ok(())
}

both_sides!(switch_to_slot_2_reaches_the_other_console, withdraw(2));
both_sides!(switch_to_slot_3_reaches_the_other_console, withdraw(3));
both_sides!(switch_to_slot_4_reaches_the_other_console, withdraw(4));
both_sides!(switch_to_slot_5_reaches_the_other_console, withdraw(5));
both_sides!(switch_to_slot_6_reaches_the_other_console, withdraw(6));

fn hit(side: Side, action: Action, slot: u8) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, action, TACKLE)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.hits[0].target_slot, slot);
    assert_eq!(remote.hits[0].target_slot, slot);
    assert!(local.hits[0].damage() > 0);
    assert_eq!(local.hits[0].damage(), remote.hits[0].damage());
    Ok(())
}

both_sides!(tackle_hits_the_new_member, hit(switch(2), 2));
both_sides!(tackle_hits_the_lead_without_a_switch, hit(SPLASH.into(), 1));

fn simultaneous(side: Side, other: Action, remote_slot: u8) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, switch(2), other)?;
    let view = t.view(side);
    assert_eq!(
        (view.after.player.slot, view.after.opponent.slot),
        (2, remote_slot)
    );
    assert!(view.hits.is_empty());
    t.assert_synced();
    Ok(())
}

both_sides!(
    two_switches_can_select_different_slots,
    simultaneous(switch(3), 3),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    a_single_switch_keeps_the_other_lead,
    simultaneous(SPLASH.into(), 1),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);

fn forced(side: Side, hp: u16, choice: Option<u8>, expected: u8) -> Result<()> {
    let team = [
        wall().hp(hp),
        mon(SQUIRTLE, [SPLASH]),
        mon(PIKACHU, [SPLASH]),
    ];
    let mut b = start(side, team, mon(RAICHU, [TACKLE]))?;
    if let Some(slot) = choice {
        b.replace(side, slot);
    }
    let t = play(&mut b, side, SPLASH, TACKLE)?;
    let remote = t.view(side.other());
    assert_eq!(remote.after.opponent.slot, expected);
    if expected == 1 {
        assert_eq!(remote.exchanges.len(), 1);
    } else {
        assert_eq!(remote.exchanges.len(), 2);
        assert_eq!(remote.exchanges[1].received, LinkAction::Switch(expected));
    }
    t.assert_synced();
    Ok(())
}

both_sides!(
    a_surviving_lead_needs_no_second_exchange,
    forced(100, None, 1),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    a_faint_selects_the_first_live_reserve,
    forced(1, None, 2),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    a_faint_sends_the_selected_third_slot,
    forced(1, Some(3), 3),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);

fn pivot(side: Side, attack: Move, slot: u8) -> Result<()> {
    let user = [mon(RAICHU, [TACKLE, U_TURN]), mon(SQUIRTLE, [TACKLE])];
    let mut b = start(side, user, wall())?;
    let t = play(&mut b, side, attack, TACKLE)?;
    let remote = t.view(side.other());
    assert_eq!(remote.exchanges.len(), usize::from(slot));
    assert_eq!(remote.hits[1].target_slot, slot);
    if slot == 2 {
        assert_eq!(remote.exchanges[1].received, LinkAction::Switch(2));
    }
    t.assert_synced();
    Ok(())
}

both_sides!(u_turn_sends_the_new_slot_before_the_reply, pivot(U_TURN, 2));
both_sides!(
    tackle_keeps_the_lead_for_the_reply,
    pivot(TACKLE, 1),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);
