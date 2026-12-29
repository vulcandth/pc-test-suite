use super::*;

fn give_up(side: Side, respond: Action, expected: Outcome) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, Forfeit, respond)?;
    assert_eq!(
        t.view(side.other()).exchanges[0].received,
        LinkAction::Forfeit
    );
    assert_eq!(t.view(side).after.outcome, expected);
    assert!(t.view(side).hits.is_empty());
    t.assert_synced();
    Ok(())
}

both_sides!(
    one_forfeit_gives_a_loss,
    give_up(TACKLE.into(), Outcome::Lost),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    simultaneous_forfeits_give_a_draw,
    give_up(Forfeit, Outcome::Draw),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);

fn result_message(side: Side, quits: bool) -> Result<()> {
    let mut b = ready()?;
    let choice = if quits { Forfeit } else { TACKLE.into() };
    let t = play(&mut b, side, choice, Forfeit)?;
    let messages = &t.view(side).messages;
    if quits {
        messages.assert_has("Got away safely!");
    } else {
        messages.assert_has(if side == Player {
            "The foe Bulbasaur fled!"
        } else {
            "The foe Squirtle fled!"
        });
    }
    Ok(())
}

both_sides!(run_confirms_the_local_forfeit, result_message(true));
both_sides!(the_winner_sees_the_remote_forfeit, result_message(false));

fn score(side: Side, action: Action, reply: Action, expected: LinkScore) -> Result<()> {
    let mut b = ready()?;
    play(&mut b, side, action, reply)?;
    assert_eq!(b.score(side)?, LinkScore::default());
    b.finish()?;
    assert_eq!(b.score(side)?, expected);
    Ok(())
}

both_sides!(
    a_win_changes_only_the_win_counter,
    score(TACKLE.into(), Forfeit, WIN)
);
both_sides!(
    a_loss_changes_only_the_loss_counter,
    score(Forfeit, TACKLE.into(), LOSS)
);
both_sides!(
    a_draw_changes_only_the_draw_counter,
    score(Forfeit, Forfeit, DRAW)
);

fn record(side: Side, winner: bool) -> Result<()> {
    let mut b = ready()?;
    let trainer = b.emulator(side.other()).word("wPlayerID")?;
    let quitter = if winner { side.other() } else { side };
    play(&mut b, quitter, Forfeit, SPLASH)?;
    b.finish()?;
    assert_eq!(b.record(side)?, (trainer, if winner { WIN } else { LOSS }));
    Ok(())
}

both_sides!(a_forfeit_adds_a_loss_against_the_remote_id, record(false));
both_sides!(
    a_remote_forfeit_adds_a_win_against_the_remote_id,
    record(true)
);

fn knockout(side: Side, movement: Move, expected: Outcome) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE, EXPLOSION]), wall().level(100))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let user = t.view(side);
    assert!(user.after.opponent.hp > 0);
    assert_eq!(user.after.outcome, expected);
    t.assert_synced();
    Ok(())
}

both_sides!(
    explosion_loses_if_the_target_survives,
    knockout(EXPLOSION, Outcome::Lost)
);
both_sides!(
    tackle_keeps_both_members_in_battle,
    knockout(TACKLE, Outcome::InProgress),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);

fn single(side: Side, attack: Move, expected: Outcome) -> Result<()> {
    let mut b = start(side, wall().hp(1), mon(RAICHU, [TACKLE, SPLASH]))?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.view(side).after.outcome, expected);
    if expected == Outcome::Lost {
        let trainer = if side == Player { "PB" } else { "PA" };
        t.view(side)
            .messages
            .assert_has(&format!("Lost against {trainer}!"));
        b.finish()?;
        assert_eq!(b.score(side)?, LOSS);
        assert_eq!(b.record(side)?.1, LOSS);
    } else {
        assert_eq!(b.score(side)?, LinkScore::default());
    }
    t.assert_synced();
    Ok(())
}

both_sides!(
    a_single_knockout_records_a_loss,
    single(TACKLE, Outcome::Lost),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    an_unfinished_battle_has_no_score,
    single(SPLASH, Outcome::InProgress),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);

fn cleanup(side: Side, finish: bool) -> Result<()> {
    let mut b = start(side, wall().hp(1), mon(RAICHU, [TACKLE]))?;
    let initial = b.party(side, Player, 1)?;
    play(&mut b, side, SPLASH, TACKLE)?;
    if finish {
        b.finish()?;
    }
    assert_eq!(
        b.party(side, Player, 1)?.hp,
        if finish { initial.hp } else { 0 }
    );
    Ok(())
}

both_sides!(
    a_fainted_member_keeps_zero_hp_before_cleanup,
    cleanup(false)
);
both_sides!(cleanup_restores_hp_after_a_loss, cleanup(true));

fn spent(side: Side, finish: bool) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE]), wall().hp(1))?;
    let initial = b.party(side, Player, 1)?.pp(TACKLE);
    play(&mut b, side, TACKLE, SPLASH)?;
    if finish {
        b.finish()?;
    }
    assert_eq!(
        b.party(side, Player, 1)?.pp(TACKLE),
        initial - u8::from(!finish)
    );
    Ok(())
}

both_sides!(a_winning_attack_spends_one_pp, spent(false));
both_sides!(cleanup_restores_pp_after_a_win, spent(true));

fn berry(side: Side, finish: bool) -> Result<()> {
    let mut b = start(
        side,
        wall().item(item::LUM_BERRY),
        mon(RAICHU, [THUNDER_WAVE]),
    )?;
    let t = play(&mut b, side, SPLASH, THUNDER_WAVE)?;
    assert_eq!(t.view(side).after.player.item, item::NO_ITEM);
    play(&mut b, side, Forfeit, THUNDER_WAVE)?;
    if finish {
        b.finish()?;
    }
    assert_eq!(
        b.party(side, Player, 1)?.item,
        if finish {
            item::LUM_BERRY
        } else {
            item::NO_ITEM
        }
    );
    Ok(())
}

both_sides!(a_consumed_berry_is_absent_before_cleanup, berry(false));
both_sides!(cleanup_restores_the_consumed_berry, berry(true));
