use super::*;

fn residual(
    side: Side,
    effect: Move,
    change: Action,
    recipient: Species,
    divisor: u16,
) -> Result<()> {
    let team = [mon(MEW, [SPLASH, BATON_PASS]), mon(recipient, [SPLASH])];
    let caster = mon(GASTLY, [effect, SPLASH]).level(20);
    let mut b = battle(side, team, caster)?;
    if effect == LEECH_SEED {
        b.accuracy_roll(side.other(), 0);
    }
    let first = play(&mut b, side, SPLASH, effect)?;
    let affliction = |user: &Active| match effect {
        LEECH_SEED => user.seeded(),
        CURSE => user.cursed(),
        _ => unreachable!(),
    };
    assert!(affliction(first.after.active(side)));
    let next = play(&mut b, side, change, SPLASH)?;
    let reserve = next.after.active(side);
    assert_eq!(reserve.slot, 2);
    assert_eq!(affliction(reserve), divisor > 0);
    let loss = reserve.max_hp.checked_div(divisor).unwrap_or(0);
    assert_eq!(reserve.max_hp - reserve.hp, loss);
    Ok(())
}

fn confusion(side: Side, change: Action, ability: Ability, expected: u8) -> Result<()> {
    let team = [
        mon(MEW, [SPLASH, BATON_PASS]),
        mon(SMEARGLE, [SPLASH]).ability(ability),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [CONFUSE_RAY, SPLASH]))?;
    b.accuracy_roll(side.other(), 0).rolls([3]);
    let t = play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    assert_eq!(t.after.active(side).confusion_turns, 5);
    if change == Action::from(BATON_PASS) {
        b.roll_in(3, 2);
    }
    let t = play(&mut b, side, change, SPLASH)?;
    let reserve = t.after.active(side);
    assert_eq!(reserve.slot, 2);
    assert_eq!(reserve.confused(), expected > 0);
    assert_eq!(reserve.confusion_turns, expected);
    Ok(())
}

fn substitute(side: Side, change: Action, retained: bool) -> Result<()> {
    let team = [mon(MEW, [SUBSTITUTE, BATON_PASS]), mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, team, mon(SNORLAX, [SEISMIC_TOSS]).level(18))?;
    let t = play(&mut b, side, SUBSTITUTE, SEISMIC_TOSS)?;
    let left = t.before.active(side).max_hp / 4 - 18;
    assert!(left > 18);
    assert_eq!(t.after.active(side).substitute_hp, left);
    let t = play(&mut b, side, change, SEISMIC_TOSS)?;
    let hit = &t.hits[0];
    assert_eq!(hit.target_slot, 2);
    assert_eq!(hit.hit_substitute, retained);
    assert_eq!(hit.substitute_before, if retained { left } else { 0 });
    assert_eq!(hit.damage(), if retained { 0 } else { 18 });
    assert_eq!(
        t.after.active(side).substitute_hp,
        if retained { left - 18 } else { 0 }
    );
    Ok(())
}

fn focus(side: Side, change: Action, retained: bool) -> Result<()> {
    let team = [
        mon(MEW, [FOCUS_ENERGY, BATON_PASS]),
        mon(MAGIKARP, [SPLASH]),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, FOCUS_ENERGY, SPLASH)?;
    assert!(t.after.active(side).focused());
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(t.after.active(side).focused(), retained);
    Ok(())
}

#[test]
fn player_baton_pass_transfers_curse_damage() -> Result<()> {
    residual(Player, CURSE, BATON_PASS.into(), SNORLAX, 4)
}

#[test]
fn player_a_switch_removes_curse_damage() -> Result<()> {
    residual(Player, CURSE, switch(2), SNORLAX, 0)
}

#[test]
fn player_baton_pass_transfers_leech_seed_damage() -> Result<()> {
    residual(Player, LEECH_SEED, BATON_PASS.into(), SNORLAX, 8)
}

#[test]
fn player_a_switch_removes_leech_seed_damage() -> Result<()> {
    residual(Player, LEECH_SEED, switch(2), SNORLAX, 0)
}

#[test]
fn player_a_grass_type_inherits_leech_seed() -> Result<()> {
    residual(Player, LEECH_SEED, BATON_PASS.into(), ODDISH, 8)
}

#[test]
fn player_a_grass_type_avoids_leech_seed_on_a_switch() -> Result<()> {
    residual(Player, LEECH_SEED, switch(2), ODDISH, 0)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn player_baton_pass_keeps_remaining_confusion() -> Result<()> {
    confusion(Player, BATON_PASS.into(), ability::TECHNICIAN, 4)
}

#[test]
fn player_own_tempo_cures_inherited_confusion() -> Result<()> {
    confusion(Player, BATON_PASS.into(), ability::OWN_TEMPO, 0)
}

#[test]
fn player_a_switch_removes_remaining_confusion() -> Result<()> {
    confusion(Player, switch(2), ability::TECHNICIAN, 0)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn player_a_damaged_substitute_keeps_its_hp() -> Result<()> {
    substitute(Player, BATON_PASS.into(), true)
}

#[test]
fn player_a_switch_exposes_the_reserve_to_the_next_hit() -> Result<()> {
    substitute(Player, switch(2), false)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn player_baton_pass_keeps_focus_energy() -> Result<()> {
    focus(Player, BATON_PASS.into(), true)
}

#[test]
fn player_a_switch_removes_focus_energy() -> Result<()> {
    focus(Player, switch(2), false)
}

#[test]
fn opponent_baton_pass_transfers_curse_damage() -> Result<()> {
    residual(Opponent, CURSE, BATON_PASS.into(), SNORLAX, 4)
}

#[test]
fn opponent_a_switch_removes_curse_damage() -> Result<()> {
    residual(Opponent, CURSE, switch(2), SNORLAX, 0)
}

#[test]
fn opponent_baton_pass_transfers_leech_seed_damage() -> Result<()> {
    residual(Opponent, LEECH_SEED, BATON_PASS.into(), SNORLAX, 8)
}

#[test]
fn opponent_a_switch_removes_leech_seed_damage() -> Result<()> {
    residual(Opponent, LEECH_SEED, switch(2), SNORLAX, 0)
}

#[test]
fn opponent_a_grass_type_inherits_leech_seed() -> Result<()> {
    residual(Opponent, LEECH_SEED, BATON_PASS.into(), ODDISH, 8)
}

#[test]
fn opponent_a_grass_type_avoids_leech_seed_on_a_switch() -> Result<()> {
    residual(Opponent, LEECH_SEED, switch(2), ODDISH, 0)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn opponent_baton_pass_keeps_remaining_confusion() -> Result<()> {
    confusion(Opponent, BATON_PASS.into(), ability::TECHNICIAN, 4)
}

#[test]
fn opponent_own_tempo_cures_inherited_confusion() -> Result<()> {
    confusion(Opponent, BATON_PASS.into(), ability::OWN_TEMPO, 0)
}

#[test]
fn opponent_a_switch_removes_remaining_confusion() -> Result<()> {
    confusion(Opponent, switch(2), ability::TECHNICIAN, 0)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn opponent_a_damaged_substitute_keeps_its_hp() -> Result<()> {
    substitute(Opponent, BATON_PASS.into(), true)
}

#[test]
fn opponent_a_switch_exposes_the_reserve_to_the_next_hit() -> Result<()> {
    substitute(Opponent, switch(2), false)
}

#[test]
#[ignore = "Baton Pass clears the effect before the reserve enters. See docs/regressions.md."]
fn opponent_baton_pass_keeps_focus_energy() -> Result<()> {
    focus(Opponent, BATON_PASS.into(), true)
}

#[test]
fn opponent_a_switch_removes_focus_energy() -> Result<()> {
    focus(Opponent, switch(2), false)
}
