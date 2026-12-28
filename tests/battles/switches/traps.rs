use super::*;
use ability::{ADAPTABILITY, RUN_AWAY};
use item::{GRIP_CLAW, NO_ITEM, SHED_SHELL};

fn check_switch(b: &Battle, side: Side, slot: u8, allowed: bool) -> Result<()> {
    let result = b.check_action(side, switch(slot));
    assert_eq!(result.is_ok(), allowed, "{result:?}");
    if let Err(error) = result {
        assert!(error.to_string().contains("trapped"), "{error}");
    }
    Ok(())
}

fn subject() -> Mon {
    mon(EEVEE, [SPLASH, BATON_PASS, U_TURN, VOLT_SWITCH]).ability(ADAPTABILITY)
}

fn start(side: Side, movement: Move, target: Mon) -> Result<Battle> {
    let team = [target, mon(MEW, [SPLASH])];
    let source = mon(SNORLAX, [movement, SPLASH, BATON_PASS, U_TURN])
        .level(40)
        .item(GRIP_CLAW);
    let mut b = battle(side, team, [source, mon(MAGIKARP, [SPLASH])])?;
    if movement != MEAN_LOOK {
        b.accuracy_roll(side.other(), 0);
    }
    let t = play(&mut b, side, SPLASH, movement)?;
    if movement == MEAN_LOOK {
        assert!(t.after.active(side.other()).mean_look());
    } else {
        assert_eq!(t.after.active(side).wrap_turns, 6);
    }
    Ok(b)
}

fn escape(side: Side, movement: Move, ability: Ability, held: Item, allowed: bool) -> Result<()> {
    let lead = subject().ability(ability).item(held);
    let b = start(side, movement, lead)?;
    check_switch(&b, side, 2, allowed)
}

fn target_leaves(side: Side, movement: Move, change: Move, retained: bool) -> Result<()> {
    let mut b = start(side, movement, subject())?;
    check_switch(&b, side, 2, false)?;
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    check_switch(&b, side, 1, !retained)
}

fn source_leaves(side: Side, movement: Move, change: Action, retained: bool) -> Result<()> {
    let mut b = start(side, movement, subject())?;
    check_switch(&b, side, 2, false)?;
    let t = play(&mut b, side, SPLASH, change)?;
    let slot = if change == Action::from(SPLASH) { 1 } else { 2 };
    assert_eq!(t.after.active(side.other()).slot, slot);
    check_switch(&b, side, 2, !retained)
}

fn damage(side: Side, movement: Move, change: Move, source: bool, trapped: bool) -> Result<()> {
    let mut b = start(side, movement, subject())?;
    let t = if source {
        play(&mut b, side, SPLASH, change)?
    } else {
        play(&mut b, side, change, SPLASH)?
    };
    let changed = if source { side.other() } else { side };
    assert_eq!(t.after.active(changed).slot, 2);
    let target = t.after.active(side);
    let loss = t.before_residual.active(side).hp - target.hp;
    assert_eq!(loss, if trapped { target.max_hp / 8 } else { 0 });
    Ok(())
}

#[test]
fn player_mean_look_prevents_a_normal_switch() -> Result<()> {
    escape(Player, MEAN_LOOK, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn player_run_away_escapes_mean_look() -> Result<()> {
    escape(Player, MEAN_LOOK, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn player_shed_shell_escapes_mean_look() -> Result<()> {
    escape(Player, MEAN_LOOK, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
fn player_baton_pass_transfers_mean_look_to_the_reserve() -> Result<()> {
    target_leaves(Player, MEAN_LOOK, BATON_PASS, true)
}

#[test]
fn player_u_turn_escapes_mean_look() -> Result<()> {
    target_leaves(Player, MEAN_LOOK, U_TURN, false)
}

#[test]
fn player_volt_switch_escapes_mean_look() -> Result<()> {
    target_leaves(Player, MEAN_LOOK, VOLT_SWITCH, false)
}

#[test]
fn player_mean_look_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Player, MEAN_LOOK, BATON_PASS.into(), false)
}

#[test]
fn player_mean_look_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Player, MEAN_LOOK, switch(2), false)
}

#[test]
fn player_mean_look_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Player, MEAN_LOOK, SPLASH.into(), true)
}

#[test]
fn player_wrap_prevents_a_normal_switch() -> Result<()> {
    escape(Player, WRAP, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn player_run_away_escapes_wrap() -> Result<()> {
    escape(Player, WRAP, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn player_shed_shell_escapes_wrap() -> Result<()> {
    escape(Player, WRAP, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_baton_pass_frees_the_reserve_from_wrap() -> Result<()> {
    target_leaves(Player, WRAP, BATON_PASS, false)
}

#[test]
fn player_u_turn_escapes_wrap() -> Result<()> {
    target_leaves(Player, WRAP, U_TURN, false)
}

#[test]
fn player_volt_switch_escapes_wrap() -> Result<()> {
    target_leaves(Player, WRAP, VOLT_SWITCH, false)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_wrap_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Player, WRAP, BATON_PASS.into(), false)
}

#[test]
fn player_wrap_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Player, WRAP, switch(2), false)
}

#[test]
fn player_wrap_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Player, WRAP, SPLASH.into(), true)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_wrap_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Player, WRAP, BATON_PASS, true, false)
}

#[test]
fn player_wrap_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Player, WRAP, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_wrap_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Player, WRAP, BATON_PASS, false, false)
}

#[test]
fn player_wrap_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Player, WRAP, U_TURN, false, false)
}

#[test]
fn player_fire_spin_prevents_a_normal_switch() -> Result<()> {
    escape(Player, FIRE_SPIN, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn player_run_away_escapes_fire_spin() -> Result<()> {
    escape(Player, FIRE_SPIN, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn player_shed_shell_escapes_fire_spin() -> Result<()> {
    escape(Player, FIRE_SPIN, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_baton_pass_frees_the_reserve_from_fire_spin() -> Result<()> {
    target_leaves(Player, FIRE_SPIN, BATON_PASS, false)
}

#[test]
fn player_u_turn_escapes_fire_spin() -> Result<()> {
    target_leaves(Player, FIRE_SPIN, U_TURN, false)
}

#[test]
fn player_volt_switch_escapes_fire_spin() -> Result<()> {
    target_leaves(Player, FIRE_SPIN, VOLT_SWITCH, false)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_fire_spin_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Player, FIRE_SPIN, BATON_PASS.into(), false)
}

#[test]
fn player_fire_spin_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Player, FIRE_SPIN, switch(2), false)
}

#[test]
fn player_fire_spin_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Player, FIRE_SPIN, SPLASH.into(), true)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_fire_spin_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Player, FIRE_SPIN, BATON_PASS, true, false)
}

#[test]
fn player_fire_spin_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Player, FIRE_SPIN, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_fire_spin_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Player, FIRE_SPIN, BATON_PASS, false, false)
}

#[test]
fn player_fire_spin_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Player, FIRE_SPIN, U_TURN, false, false)
}

#[test]
fn player_whirlpool_prevents_a_normal_switch() -> Result<()> {
    escape(Player, WHIRLPOOL, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn player_run_away_escapes_whirlpool() -> Result<()> {
    escape(Player, WHIRLPOOL, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn player_shed_shell_escapes_whirlpool() -> Result<()> {
    escape(Player, WHIRLPOOL, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_baton_pass_frees_the_reserve_from_whirlpool() -> Result<()> {
    target_leaves(Player, WHIRLPOOL, BATON_PASS, false)
}

#[test]
fn player_u_turn_escapes_whirlpool() -> Result<()> {
    target_leaves(Player, WHIRLPOOL, U_TURN, false)
}

#[test]
fn player_volt_switch_escapes_whirlpool() -> Result<()> {
    target_leaves(Player, WHIRLPOOL, VOLT_SWITCH, false)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_whirlpool_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Player, WHIRLPOOL, BATON_PASS.into(), false)
}

#[test]
fn player_whirlpool_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Player, WHIRLPOOL, switch(2), false)
}

#[test]
fn player_whirlpool_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Player, WHIRLPOOL, SPLASH.into(), true)
}

#[test]
#[ignore = "A trap stays active after the opponent uses Baton Pass. See docs/regressions.md."]
fn player_whirlpool_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Player, WHIRLPOOL, BATON_PASS, true, false)
}

#[test]
fn player_whirlpool_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Player, WHIRLPOOL, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn player_whirlpool_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Player, WHIRLPOOL, BATON_PASS, false, false)
}

#[test]
fn player_whirlpool_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Player, WHIRLPOOL, U_TURN, false, false)
}

#[test]
fn opponent_mean_look_prevents_a_normal_switch() -> Result<()> {
    escape(Opponent, MEAN_LOOK, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn opponent_run_away_escapes_mean_look() -> Result<()> {
    escape(Opponent, MEAN_LOOK, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn opponent_shed_shell_escapes_mean_look() -> Result<()> {
    escape(Opponent, MEAN_LOOK, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
fn opponent_baton_pass_transfers_mean_look_to_the_reserve() -> Result<()> {
    target_leaves(Opponent, MEAN_LOOK, BATON_PASS, true)
}

#[test]
fn opponent_u_turn_escapes_mean_look() -> Result<()> {
    target_leaves(Opponent, MEAN_LOOK, U_TURN, false)
}

#[test]
fn opponent_volt_switch_escapes_mean_look() -> Result<()> {
    target_leaves(Opponent, MEAN_LOOK, VOLT_SWITCH, false)
}

#[test]
fn opponent_mean_look_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Opponent, MEAN_LOOK, BATON_PASS.into(), false)
}

#[test]
fn opponent_mean_look_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Opponent, MEAN_LOOK, switch(2), false)
}

#[test]
fn opponent_mean_look_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Opponent, MEAN_LOOK, SPLASH.into(), true)
}

#[test]
fn opponent_wrap_prevents_a_normal_switch() -> Result<()> {
    escape(Opponent, WRAP, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn opponent_run_away_escapes_wrap() -> Result<()> {
    escape(Opponent, WRAP, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn opponent_shed_shell_escapes_wrap() -> Result<()> {
    escape(Opponent, WRAP, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_baton_pass_frees_the_reserve_from_wrap() -> Result<()> {
    target_leaves(Opponent, WRAP, BATON_PASS, false)
}

#[test]
fn opponent_u_turn_escapes_wrap() -> Result<()> {
    target_leaves(Opponent, WRAP, U_TURN, false)
}

#[test]
fn opponent_volt_switch_escapes_wrap() -> Result<()> {
    target_leaves(Opponent, WRAP, VOLT_SWITCH, false)
}

#[test]
fn opponent_wrap_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Opponent, WRAP, BATON_PASS.into(), false)
}

#[test]
fn opponent_wrap_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Opponent, WRAP, switch(2), false)
}

#[test]
fn opponent_wrap_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Opponent, WRAP, SPLASH.into(), true)
}

#[test]
fn opponent_wrap_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Opponent, WRAP, BATON_PASS, true, false)
}

#[test]
fn opponent_wrap_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Opponent, WRAP, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_wrap_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Opponent, WRAP, BATON_PASS, false, false)
}

#[test]
fn opponent_wrap_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Opponent, WRAP, U_TURN, false, false)
}

#[test]
fn opponent_fire_spin_prevents_a_normal_switch() -> Result<()> {
    escape(Opponent, FIRE_SPIN, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn opponent_run_away_escapes_fire_spin() -> Result<()> {
    escape(Opponent, FIRE_SPIN, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn opponent_shed_shell_escapes_fire_spin() -> Result<()> {
    escape(Opponent, FIRE_SPIN, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_baton_pass_frees_the_reserve_from_fire_spin() -> Result<()> {
    target_leaves(Opponent, FIRE_SPIN, BATON_PASS, false)
}

#[test]
fn opponent_u_turn_escapes_fire_spin() -> Result<()> {
    target_leaves(Opponent, FIRE_SPIN, U_TURN, false)
}

#[test]
fn opponent_volt_switch_escapes_fire_spin() -> Result<()> {
    target_leaves(Opponent, FIRE_SPIN, VOLT_SWITCH, false)
}

#[test]
fn opponent_fire_spin_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Opponent, FIRE_SPIN, BATON_PASS.into(), false)
}

#[test]
fn opponent_fire_spin_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Opponent, FIRE_SPIN, switch(2), false)
}

#[test]
fn opponent_fire_spin_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Opponent, FIRE_SPIN, SPLASH.into(), true)
}

#[test]
fn opponent_fire_spin_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Opponent, FIRE_SPIN, BATON_PASS, true, false)
}

#[test]
fn opponent_fire_spin_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Opponent, FIRE_SPIN, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_fire_spin_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Opponent, FIRE_SPIN, BATON_PASS, false, false)
}

#[test]
fn opponent_fire_spin_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Opponent, FIRE_SPIN, U_TURN, false, false)
}

#[test]
fn opponent_whirlpool_prevents_a_normal_switch() -> Result<()> {
    escape(Opponent, WHIRLPOOL, ADAPTABILITY, NO_ITEM, false)
}

#[test]
fn opponent_run_away_escapes_whirlpool() -> Result<()> {
    escape(Opponent, WHIRLPOOL, RUN_AWAY, NO_ITEM, true)
}

#[test]
fn opponent_shed_shell_escapes_whirlpool() -> Result<()> {
    escape(Opponent, WHIRLPOOL, ADAPTABILITY, SHED_SHELL, true)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_baton_pass_frees_the_reserve_from_whirlpool() -> Result<()> {
    target_leaves(Opponent, WHIRLPOOL, BATON_PASS, false)
}

#[test]
fn opponent_u_turn_escapes_whirlpool() -> Result<()> {
    target_leaves(Opponent, WHIRLPOOL, U_TURN, false)
}

#[test]
fn opponent_volt_switch_escapes_whirlpool() -> Result<()> {
    target_leaves(Opponent, WHIRLPOOL, VOLT_SWITCH, false)
}

#[test]
fn opponent_whirlpool_ends_when_the_source_uses_baton_pass() -> Result<()> {
    source_leaves(Opponent, WHIRLPOOL, BATON_PASS.into(), false)
}

#[test]
fn opponent_whirlpool_ends_when_the_source_switches() -> Result<()> {
    source_leaves(Opponent, WHIRLPOOL, switch(2), false)
}

#[test]
fn opponent_whirlpool_continues_if_the_source_stays() -> Result<()> {
    source_leaves(Opponent, WHIRLPOOL, SPLASH.into(), true)
}

#[test]
fn opponent_whirlpool_damage_ends_when_the_source_uses_baton_pass() -> Result<()> {
    damage(Opponent, WHIRLPOOL, BATON_PASS, true, false)
}

#[test]
fn opponent_whirlpool_damage_ends_when_the_source_uses_u_turn() -> Result<()> {
    damage(Opponent, WHIRLPOOL, U_TURN, true, false)
}

#[test]
#[ignore = "Baton Pass transfers the binding effect to the replacement. See docs/regressions.md."]
fn opponent_whirlpool_damage_ends_when_the_target_uses_baton_pass() -> Result<()> {
    damage(Opponent, WHIRLPOOL, BATON_PASS, false, false)
}

#[test]
fn opponent_whirlpool_damage_ends_when_the_target_uses_u_turn() -> Result<()> {
    damage(Opponent, WHIRLPOOL, U_TURN, false, false)
}
