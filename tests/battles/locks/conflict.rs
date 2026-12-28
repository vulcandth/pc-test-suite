use super::*;

fn overlap(side: Side, first: Move, next: Move, expected: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [WATER_GUN, TACKLE]),
        mon(SNORLAX, [ENCORE, DISABLE, SPLASH]),
    )?;
    play(&mut b, side, TACKLE, first)?;
    play(&mut b, side, TACKLE, next)?;
    let user = b.state().active(side);
    assert_eq!(user.encored_move, (first == ENCORE).then_some(TACKLE));
    assert_eq!(user.disabled_move, (next == DISABLE).then_some(TACKLE));
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(expected)]);
    let t = play(&mut b, side, expected, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, expected);
    Ok(())
}

#[test]
fn player_disable_during_encore_requires_struggle() -> Result<()> {
    overlap(Player, ENCORE, DISABLE, STRUGGLE)
}

#[test]
fn player_encore_without_disable_requires_tackle() -> Result<()> {
    overlap(Player, ENCORE, SPLASH, TACKLE)
}

#[test]
fn player_disable_without_encore_allows_water_gun() -> Result<()> {
    overlap(Player, SPLASH, DISABLE, WATER_GUN)
}

#[test]
fn opponent_disable_during_encore_requires_struggle() -> Result<()> {
    overlap(Opponent, ENCORE, DISABLE, STRUGGLE)
}

#[test]
fn opponent_encore_without_disable_requires_tackle() -> Result<()> {
    overlap(Opponent, ENCORE, SPLASH, TACKLE)
}

#[test]
fn opponent_disable_without_encore_allows_water_gun() -> Result<()> {
    overlap(Opponent, SPLASH, DISABLE, WATER_GUN)
}

fn clears(side: Side, effect: Move, leave: bool) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH, TACKLE]), mon(EEVEE, [SPLASH, TACKLE])],
        mon(SNORLAX, [effect, SPLASH]),
    )?;
    play(&mut b, side, TACKLE, effect)?;
    if leave {
        play(&mut b, side, switch(2), SPLASH)?;
        let bench = b.state().active(side);
        assert_eq!(bench.slot, 2);
        assert_eq!(bench.disabled_move, None);
        assert_eq!(bench.encored_move, None);
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        let repeated = if effect == DISABLE { SPLASH } else { TACKLE };
        play(&mut b, side, repeated, SPLASH)?;
        play(&mut b, side, repeated, SPLASH)?;
    }
    let active = b.state().active(side);
    assert_eq!(active.slot, 1);
    assert_eq!(
        active.disabled_move,
        (!leave && effect == DISABLE).then_some(TACKLE)
    );
    assert_eq!(
        active.encored_move,
        (!leave && effect == ENCORE).then_some(TACKLE)
    );
    assert_eq!(b.fight_menu(side)?.blocked.is_empty(), leave);
    Ok(())
}

#[test]
fn player_switching_out_clears_encore() -> Result<()> {
    clears(Player, ENCORE, true)
}

#[test]
fn player_staying_in_keeps_encore() -> Result<()> {
    clears(Player, ENCORE, false)
}

#[test]
fn player_switching_out_clears_disable() -> Result<()> {
    clears(Player, DISABLE, true)
}

#[test]
fn player_staying_in_keeps_disable() -> Result<()> {
    clears(Player, DISABLE, false)
}

#[test]
fn opponent_switching_out_clears_encore() -> Result<()> {
    clears(Opponent, ENCORE, true)
}

#[test]
fn opponent_staying_in_keeps_encore() -> Result<()> {
    clears(Opponent, ENCORE, false)
}

#[test]
fn opponent_switching_out_clears_disable() -> Result<()> {
    clears(Opponent, DISABLE, true)
}

#[test]
fn opponent_staying_in_keeps_disable() -> Result<()> {
    clears(Opponent, DISABLE, false)
}
