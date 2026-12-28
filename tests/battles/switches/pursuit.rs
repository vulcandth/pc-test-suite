use super::*;
use crate::support::sides::builder;

// The first argument identifies the Pursuit user. Both targets have the same Defense.
fn attempt(side: Side, change: Action, slower: bool) -> Result<(Battle, Hit)> {
    let user = mon(RAICHU, [PURSUIT]).ability(ability::NO_GUARD);
    let target = mon(EEVEE, [BATON_PASS, U_TURN, VOLT_SWITCH, TELEPORT]);
    let mut b = builder(side, user, [target, mon(EEVEE, [SPLASH])])
        .stage(side, Speed, if slower { -4 } else { 0 })
        .start()?;
    assert_eq!(
        b.effective_speed(side)? < b.effective_speed(side.other())?,
        slower
    );
    let pivot = matches!(change, Action::Move(U_TURN | VOLT_SWITCH));
    for _ in 0..=u8::from(pivot) {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = play(&mut b, side, PURSUIT, change)?;
    assert_eq!(t.after.active(side.other()).slot, 2);
    let mut strikes = t.hits_by(side);
    let hit = *strikes.next().expect("Pursuit must hit");
    assert!(strikes.next().is_none());
    assert_eq!(hit.movement, PURSUIT);
    assert!(hit.hp_after > 0);
    Ok((b, hit))
}

fn recipient(side: Side, change: Action, slower: bool, slot: u8) -> Result<()> {
    let (b, hit) = attempt(side, change, slower)?;
    assert_eq!(hit.target_slot, slot);
    assert_eq!(b.party(side.other(), slot)?.hp, hit.hp_after);
    let other = b.party(side.other(), 3 - slot)?;
    assert_eq!(other.hp, other.max_hp);
    Ok(())
}

fn strength(side: Side, change: Action, slower: bool, factor: u16) -> Result<()> {
    let user = mon(RAICHU, [PURSUIT]).ability(ability::NO_GUARD);
    let mut control = battle(side, user, mon(EEVEE, [SPLASH]))?;
    control.roll_in(24, 23).roll_in(16, 15);
    let base = play(&mut control, side, PURSUIT, SPLASH)?.hits[0].damage();
    assert!(base > 0);
    let (_b, hit) = attempt(side, change, slower)?;
    assert_eq!(hit.damage(), factor * base);
    Ok(())
}

#[test]
fn player_hits_slot_1_during_a_normal_switch() -> Result<()> {
    recipient(Player, switch(2), true, 1)
}

#[test]
fn player_double_damage_during_a_normal_switch() -> Result<()> {
    strength(Player, switch(2), true, 2)
}

#[test]
fn player_hits_slot_2_during_a_fast_baton_pass() -> Result<()> {
    recipient(Player, BATON_PASS.into(), true, 2)
}

#[test]
fn player_normal_damage_during_a_fast_baton_pass() -> Result<()> {
    strength(Player, BATON_PASS.into(), true, 1)
}

#[test]
fn player_hits_slot_1_during_a_slow_baton_pass() -> Result<()> {
    recipient(Player, BATON_PASS.into(), false, 1)
}

#[test]
fn player_normal_damage_during_a_slow_baton_pass() -> Result<()> {
    strength(Player, BATON_PASS.into(), false, 1)
}

#[test]
fn player_hits_slot_1_during_a_fast_u_turn() -> Result<()> {
    recipient(Player, U_TURN.into(), true, 1)
}

#[test]
fn player_double_damage_during_a_fast_u_turn() -> Result<()> {
    strength(Player, U_TURN.into(), true, 2)
}

#[test]
fn player_hits_slot_1_during_a_slow_u_turn() -> Result<()> {
    recipient(Player, U_TURN.into(), false, 1)
}

#[test]
fn player_normal_damage_during_a_slow_u_turn() -> Result<()> {
    strength(Player, U_TURN.into(), false, 1)
}

#[test]
fn player_hits_slot_1_during_a_fast_volt_switch() -> Result<()> {
    recipient(Player, VOLT_SWITCH.into(), true, 1)
}

#[test]
fn player_double_damage_during_a_fast_volt_switch() -> Result<()> {
    strength(Player, VOLT_SWITCH.into(), true, 2)
}

#[test]
fn player_hits_slot_1_during_a_slow_volt_switch() -> Result<()> {
    recipient(Player, VOLT_SWITCH.into(), false, 1)
}

#[test]
fn player_normal_damage_during_a_slow_volt_switch() -> Result<()> {
    strength(Player, VOLT_SWITCH.into(), false, 1)
}

#[test]
fn player_hits_slot_1_during_teleport() -> Result<()> {
    recipient(Player, TELEPORT.into(), true, 1)
}

#[test]
fn player_normal_damage_during_teleport() -> Result<()> {
    strength(Player, TELEPORT.into(), true, 1)
}

#[test]
fn opponent_hits_slot_1_during_a_normal_switch() -> Result<()> {
    recipient(Opponent, switch(2), true, 1)
}

#[test]
fn opponent_double_damage_during_a_normal_switch() -> Result<()> {
    strength(Opponent, switch(2), true, 2)
}

#[test]
fn opponent_hits_slot_2_during_a_fast_baton_pass() -> Result<()> {
    recipient(Opponent, BATON_PASS.into(), true, 2)
}

#[test]
fn opponent_normal_damage_during_a_fast_baton_pass() -> Result<()> {
    strength(Opponent, BATON_PASS.into(), true, 1)
}

#[test]
fn opponent_hits_slot_1_during_a_slow_baton_pass() -> Result<()> {
    recipient(Opponent, BATON_PASS.into(), false, 1)
}

#[test]
fn opponent_normal_damage_during_a_slow_baton_pass() -> Result<()> {
    strength(Opponent, BATON_PASS.into(), false, 1)
}

#[test]
fn opponent_hits_slot_1_during_a_fast_u_turn() -> Result<()> {
    recipient(Opponent, U_TURN.into(), true, 1)
}

#[test]
fn opponent_double_damage_during_a_fast_u_turn() -> Result<()> {
    strength(Opponent, U_TURN.into(), true, 2)
}

#[test]
fn opponent_hits_slot_1_during_a_slow_u_turn() -> Result<()> {
    recipient(Opponent, U_TURN.into(), false, 1)
}

#[test]
fn opponent_normal_damage_during_a_slow_u_turn() -> Result<()> {
    strength(Opponent, U_TURN.into(), false, 1)
}

#[test]
fn opponent_hits_slot_1_during_a_fast_volt_switch() -> Result<()> {
    recipient(Opponent, VOLT_SWITCH.into(), true, 1)
}

#[test]
fn opponent_double_damage_during_a_fast_volt_switch() -> Result<()> {
    strength(Opponent, VOLT_SWITCH.into(), true, 2)
}

#[test]
fn opponent_hits_slot_1_during_a_slow_volt_switch() -> Result<()> {
    recipient(Opponent, VOLT_SWITCH.into(), false, 1)
}

#[test]
fn opponent_normal_damage_during_a_slow_volt_switch() -> Result<()> {
    strength(Opponent, VOLT_SWITCH.into(), false, 1)
}

#[test]
fn opponent_hits_slot_1_during_teleport() -> Result<()> {
    recipient(Opponent, TELEPORT.into(), true, 1)
}

#[test]
fn opponent_normal_damage_during_teleport() -> Result<()> {
    strength(Opponent, TELEPORT.into(), true, 1)
}
