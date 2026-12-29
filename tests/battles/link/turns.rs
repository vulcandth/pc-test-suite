use super::*;

fn attack(side: Side, movement: Move) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    if movement == TACKLE {
        assert_eq!(local.hits[0].user, Player);
        assert_eq!(remote.hits[0].user, Opponent);
        assert!(local.hits[0].damage() > 0);
        assert_eq!(local.hits[0].damage(), remote.hits[0].damage());
    } else {
        assert!(local.hits.is_empty());
        assert!(remote.hits.is_empty());
    }
    t.assert_synced();
    Ok(())
}

both_sides!(
    tackle_removes_the_same_hp_on_both_consoles,
    attack(TACKLE),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    splash_does_not_add_a_hit_to_either_view,
    attack(SPLASH),
    ignore_both = "The consoles have different ability records. See docs/regressions.md."
);

fn speed(side: Side, movement: Move, first: Side) -> Result<()> {
    let mut b = start(side, wall(), mon(RAICHU, [TACKLE]))?;
    let t = play(&mut b, side, movement, TACKLE)?;
    assert_eq!(t.view(side).first, Some(first));
    assert_eq!(t.view(side.other()).first, Some(first.other()));
    t.assert_synced();
    Ok(())
}

both_sides!(
    quick_attack_precedes_the_faster_member,
    speed(QUICK_ATTACK, Player),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    tackle_follows_the_faster_member,
    speed(TACKLE, Opponent),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);

fn tied(value: u8, expected: Side) -> Result<()> {
    let mut sequence = STREAM;
    sequence[9] = 250; // Leave room for an odd value below the control bytes.
    // Entry abilities can also compare Speed. Use the same low bit at each position.
    for byte in &mut sequence {
        *byte = (*byte & !1) | value;
    }
    let mut b = LinkBattle::builder(wall(), wall())
        .random(sequence)
        .start()?;
    let t = b.turn(TACKLE, TACKLE)?;
    let a = t.view(Player);
    let z = t.view(Opponent);
    assert_eq!(a.first, Some(expected));
    assert_eq!(z.first, Some(expected.other()));
    assert_eq!(a.hits[0].user, expected);
    assert_eq!(z.hits[0].user, expected.other());
    t.assert_synced();
    Ok(())
}

#[test]
fn the_clock_source_wins_a_tie_on_an_even_byte() -> Result<()> {
    tied(0, Player)
}

#[test]
fn the_other_console_wins_a_tie_on_an_odd_byte() -> Result<()> {
    tied(1, Opponent)
}

fn text(side: Side, movement: Move) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let name = if side == Player {
        "Squirtle"
    } else {
        "Bulbasaur"
    };
    let line = format!("{name} used Tackle!");
    let other = format!("Foe {line}");
    let local = &t.view(side).messages;
    let remote = &t.view(side.other()).messages;
    if movement == TACKLE {
        local.assert_has(&line);
        remote.assert_has(&other);
        assert!(!remote.has(&line));
        assert!(!local.has(&other));
    } else {
        local.assert_absent("Tackle");
        remote.assert_absent("Tackle");
    }
    Ok(())
}

both_sides!(only_the_remote_message_says_foe, text(TACKLE));
both_sides!(a_splash_turn_has_no_tackle_message, text(SPLASH));

fn charge(side: Side, movement: Move, locked: bool) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [SPLASH, DIG]), wall())?;
    let first = play(&mut b, side, movement, TACKLE)?;
    assert_eq!(
        first.view(side.other()).after.opponent.underground(),
        locked
    );
    assert_eq!(b.check_action(side, Continue).is_ok(), locked);
    let reply = if locked { Continue } else { SPLASH.into() };
    let next = play(&mut b, side, reply, TACKLE)?;
    let remote = next.view(side.other());
    assert!(!remote.after.opponent.underground());
    assert_eq!(remote.hits.iter().any(|hit| hit.movement == DIG), locked);
    assert_eq!(
        remote.after.opponent.pp(DIG),
        first.view(side).after.player.pp(DIG)
    );
    next.assert_synced();
    Ok(())
}

both_sides!(
    dig_continues_across_the_next_exchange,
    charge(DIG, true),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    splash_permits_a_new_choice,
    charge(SPLASH, false),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);

fn guard(side: Side, movement: Move, blocked: bool) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [SPLASH, PROTECT]), wall())?;
    let t = play(&mut b, side, movement, TACKLE)?;
    assert_eq!(t.view(side.other()).hits.is_empty(), blocked);
    t.assert_synced();
    Ok(())
}

both_sides!(
    protect_blocks_the_remote_attack,
    guard(PROTECT, true),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    splash_allows_the_remote_attack,
    guard(SPLASH, false),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);

fn cure(side: Side, item: Item, expected: Status) -> Result<()> {
    let mut b = start(side, wall().item(item), mon(RAICHU, [THUNDER_WAVE]))?;
    let t = play(&mut b, side, SPLASH, THUNDER_WAVE)?;
    let user = t.view(side.other()).after.opponent;
    assert_eq!(user.status, expected);
    assert_eq!(user.item, item::NO_ITEM);
    t.assert_synced();
    Ok(())
}

both_sides!(
    a_lum_berry_cures_paralysis_in_each_view,
    cure(item::LUM_BERRY, Status::Healthy),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    paralysis_remains_without_a_berry,
    cure(item::NO_ITEM, Status::Paralysis),
    ignore_opponent = "The consoles have different ability records. See docs/regressions.md."
);
