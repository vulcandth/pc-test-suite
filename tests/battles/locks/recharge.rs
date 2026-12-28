use super::*;

fn verify(b: &mut Battle, side: Side, movement: Move, needed: bool) -> Result<()> {
    let user = b.state().active(side);
    assert_eq!(user.recharging(), needed);
    assert_eq!(user.pp(movement), 0);
    if needed {
        assert_eq!(b.fight_menu(side)?.actions, [Continue]);
        assert!(b.check_action(side, switch(2)).is_err());
        let t = play(b, side, Continue, SPLASH)?;
        assert!(t.hits.is_empty());
        t.messages.assert_contains("must recharge!");
        assert!(!t.after.active(side).recharging());
        assert_eq!(t.after.active(side).pp(movement), 0);
    }
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(SPLASH)]);
    assert!(b.check_action(side, Continue).is_err());
    b.check_action(side, switch(2))
}

fn hit(side: Side, movement: Move, reply: Move, roll: Option<u8>, success: bool) -> Result<()> {
    let team = [
        mon(MEW, [movement, SPLASH]).pp(movement, 1),
        mon(MAGIKARP, [SPLASH]),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH, PROTECT]))?;
    if let Some(value) = roll {
        b.accuracy_roll(side, value);
    }
    let t = play(&mut b, side, movement, reply)?;
    assert_eq!(t.hits.len(), usize::from(success));
    verify(&mut b, side, movement, success)
}

#[test]
fn player_hyper_beam_hit_uses_one_recharge_turn() -> Result<()> {
    hit(Player, HYPER_BEAM, SPLASH, Some(89), true)
}

#[test]
fn player_hyper_beam_miss_needs_no_recharge() -> Result<()> {
    hit(Player, HYPER_BEAM, SPLASH, Some(90), false)
}

#[test]
fn player_protect_stops_hyper_beam_and_its_recharge() -> Result<()> {
    hit(Player, HYPER_BEAM, PROTECT, None, false)
}

#[test]
fn player_giga_impact_hit_uses_one_recharge_turn() -> Result<()> {
    hit(Player, GIGA_IMPACT, SPLASH, Some(89), true)
}

#[test]
fn player_giga_impact_miss_needs_no_recharge() -> Result<()> {
    hit(Player, GIGA_IMPACT, SPLASH, Some(90), false)
}

#[test]
fn player_protect_stops_giga_impact_and_its_recharge() -> Result<()> {
    hit(Player, GIGA_IMPACT, PROTECT, None, false)
}

#[test]
fn opponent_hyper_beam_hit_uses_one_recharge_turn() -> Result<()> {
    hit(Opponent, HYPER_BEAM, SPLASH, Some(89), true)
}

#[test]
fn opponent_hyper_beam_miss_needs_no_recharge() -> Result<()> {
    hit(Opponent, HYPER_BEAM, SPLASH, Some(90), false)
}

#[test]
fn opponent_protect_stops_hyper_beam_and_its_recharge() -> Result<()> {
    hit(Opponent, HYPER_BEAM, PROTECT, None, false)
}

#[test]
fn opponent_giga_impact_hit_uses_one_recharge_turn() -> Result<()> {
    hit(Opponent, GIGA_IMPACT, SPLASH, Some(89), true)
}

#[test]
fn opponent_giga_impact_miss_needs_no_recharge() -> Result<()> {
    hit(Opponent, GIGA_IMPACT, SPLASH, Some(90), false)
}

#[test]
fn opponent_protect_stops_giga_impact_and_its_recharge() -> Result<()> {
    hit(Opponent, GIGA_IMPACT, PROTECT, None, false)
}

fn drop(side: Side, movement: Move, success: bool) -> Result<()> {
    let team = [
        mon(MEW, [movement, SPLASH]).pp(movement, 1),
        mon(MAGIKARP, [SPLASH]),
    ];
    let foe = [mon(EEVEE, [SPLASH]).hp(1), mon(SNORLAX, [SPLASH])];
    let mut b = battle(side, team, foe)?;
    b.accuracy_roll(side, if success { 89 } else { 90 });
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(
        t.after.active(side.other()).slot,
        if success { 2 } else { 1 }
    );
    verify(&mut b, side, movement, success)
}

#[test]
fn player_hyper_beam_needs_recharge_after_a_knockout() -> Result<()> {
    drop(Player, HYPER_BEAM, true)
}

#[test]
fn player_hyper_beam_miss_leaves_a_one_hp_target_in_battle() -> Result<()> {
    drop(Player, HYPER_BEAM, false)
}

#[test]
fn player_giga_impact_needs_recharge_after_a_knockout() -> Result<()> {
    drop(Player, GIGA_IMPACT, true)
}

#[test]
fn player_giga_impact_miss_leaves_a_one_hp_target_in_battle() -> Result<()> {
    drop(Player, GIGA_IMPACT, false)
}

#[test]
fn opponent_hyper_beam_needs_recharge_after_a_knockout() -> Result<()> {
    drop(Opponent, HYPER_BEAM, true)
}

#[test]
fn opponent_hyper_beam_miss_leaves_a_one_hp_target_in_battle() -> Result<()> {
    drop(Opponent, HYPER_BEAM, false)
}

#[test]
fn opponent_giga_impact_needs_recharge_after_a_knockout() -> Result<()> {
    drop(Opponent, GIGA_IMPACT, true)
}

#[test]
fn opponent_giga_impact_miss_leaves_a_one_hp_target_in_battle() -> Result<()> {
    drop(Opponent, GIGA_IMPACT, false)
}

fn shield(side: Side, movement: Move, success: bool) -> Result<()> {
    let team = [
        mon(MEW, [movement, SPLASH]).pp(movement, 1),
        mon(MAGIKARP, [SPLASH]),
    ];
    let mut b = battle(side, team, mon(EEVEE, [SUBSTITUTE, SPLASH]))?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    b.accuracy_roll(side, if success { 89 } else { 90 });
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side.other()).behind_substitute(), !success);
    assert_eq!(
        t.before.active(side.other()).hp,
        t.after.active(side.other()).hp
    );
    verify(&mut b, side, movement, success)
}

#[test]
fn player_hyper_beam_needs_recharge_after_breaking_a_substitute() -> Result<()> {
    shield(Player, HYPER_BEAM, true)
}

#[test]
fn player_hyper_beam_needs_no_recharge_after_missing_a_substitute() -> Result<()> {
    shield(Player, HYPER_BEAM, false)
}

#[test]
fn player_giga_impact_needs_recharge_after_breaking_a_substitute() -> Result<()> {
    shield(Player, GIGA_IMPACT, true)
}

#[test]
fn player_giga_impact_needs_no_recharge_after_missing_a_substitute() -> Result<()> {
    shield(Player, GIGA_IMPACT, false)
}

#[test]
fn opponent_hyper_beam_needs_recharge_after_breaking_a_substitute() -> Result<()> {
    shield(Opponent, HYPER_BEAM, true)
}

#[test]
fn opponent_hyper_beam_needs_no_recharge_after_missing_a_substitute() -> Result<()> {
    shield(Opponent, HYPER_BEAM, false)
}

#[test]
fn opponent_giga_impact_needs_recharge_after_breaking_a_substitute() -> Result<()> {
    shield(Opponent, GIGA_IMPACT, true)
}

#[test]
fn opponent_giga_impact_needs_no_recharge_after_missing_a_substitute() -> Result<()> {
    shield(Opponent, GIGA_IMPACT, false)
}
