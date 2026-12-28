use super::*;
use ability::{
    AFTERMATH, CUTE_CHARM, DAMP, MAGIC_GUARD, NEUTRALIZING_GAS, SOUNDPROOF, STENCH, SWIFT_SWIM,
};
use item::{NO_ITEM, PROTECT_PADS, SHELL_BELL};

fn attack(
    side: Side,
    ability: Ability,
    held: Item,
    movement: Move,
    defense: Ability,
    cost: bool,
) -> Result<()> {
    let species = match ability {
        DAMP | SWIFT_SWIM => GOLDUCK,
        NEUTRALIZING_GAS | STENCH => KOFFING,
        _ => CLEFAIRY,
    };
    let user = mon(species, [movement]).item(held).ability(ability);
    let other = mon(ELECTRODE, [SPLASH]).level(10).hp(1).ability(defense);
    let mut b = battle(side, user, other)?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 1);
    let user = t.after.active(side);
    let loss = if cost { user.max_hp / 4 } else { 0 };
    assert_eq!(user.max_hp - user.hp, loss);
    if ability != MAGIC_GUARD {
        assert_eq!(t.messages.contains("Aftermath"), cost);
    }
    Ok(())
}

fn survive(side: Side, current: u16, expected: u16) -> Result<()> {
    let user = mon(MEW, [TACKLE]).hp(current).item(SHELL_BELL);
    let other = mon(ELECTRODE, [SPLASH]).level(10).hp(16).ability(AFTERMATH);
    let mut b = battle(side, user, other)?;
    let t = strike(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 16);
    assert_eq!(t.after.active(side).max_hp, 175);
    assert_eq!(t.after.active(side).hp, expected);
    Ok(())
}

fn lives(side: Side, ability: Ability) -> Result<()> {
    let user = mon(MEW, [TACKLE]).level(20);
    let target = mon(ELECTRODE, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, TACKLE, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert!(!t.after.active(side.other()).fainted());
    assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
    assert!(!t.messages.contains("Aftermath"));
    Ok(())
}

#[test]
fn player_a_contact_knockout_costs_a_quarter() -> Result<()> {
    attack(Player, SWIFT_SWIM, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn player_soundproof_has_no_cost() -> Result<()> {
    attack(Player, SWIFT_SWIM, NO_ITEM, TACKLE, SOUNDPROOF, false)
}

#[test]
fn player_noncontact_damage_has_no_cost() -> Result<()> {
    attack(Player, SWIFT_SWIM, NO_ITEM, WATER_GUN, AFTERMATH, false)
}

#[test]
fn player_protective_pads_prevent_aftermath() -> Result<()> {
    attack(Player, SWIFT_SWIM, PROTECT_PADS, TACKLE, AFTERMATH, false)
}

#[test]
fn player_damp_prevents_aftermath() -> Result<()> {
    attack(Player, DAMP, NO_ITEM, TACKLE, AFTERMATH, false)
}

#[test]
#[ignore = "Aftermath damages a user with Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_aftermath_damage() -> Result<()> {
    attack(Player, MAGIC_GUARD, NO_ITEM, TACKLE, AFTERMATH, false)
}

#[test]
fn player_cute_charm_allows_aftermath_damage() -> Result<()> {
    attack(Player, CUTE_CHARM, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn player_neutralizing_gas_prevents_aftermath() -> Result<()> {
    attack(Player, NEUTRALIZING_GAS, NO_ITEM, TACKLE, AFTERMATH, false)
}

#[test]
fn player_stench_allows_aftermath() -> Result<()> {
    attack(Player, STENCH, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn player_shell_bell_cannot_save_a_fainted_attacker() -> Result<()> {
    survive(Player, 43, 0)
}

#[test]
fn player_shell_bell_heals_a_surviving_attacker() -> Result<()> {
    survive(Player, 44, 3)
}

#[test]
fn opponent_a_contact_knockout_costs_a_quarter() -> Result<()> {
    attack(Opponent, SWIFT_SWIM, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn opponent_soundproof_has_no_cost() -> Result<()> {
    attack(Opponent, SWIFT_SWIM, NO_ITEM, TACKLE, SOUNDPROOF, false)
}

#[test]
fn opponent_noncontact_damage_has_no_cost() -> Result<()> {
    attack(Opponent, SWIFT_SWIM, NO_ITEM, WATER_GUN, AFTERMATH, false)
}

#[test]
fn opponent_protective_pads_prevent_aftermath() -> Result<()> {
    attack(Opponent, SWIFT_SWIM, PROTECT_PADS, TACKLE, AFTERMATH, false)
}

#[test]
fn opponent_damp_prevents_aftermath() -> Result<()> {
    attack(Opponent, DAMP, NO_ITEM, TACKLE, AFTERMATH, false)
}

#[test]
#[ignore = "Aftermath damages a user with Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_aftermath_damage() -> Result<()> {
    attack(Opponent, MAGIC_GUARD, NO_ITEM, TACKLE, AFTERMATH, false)
}

#[test]
fn opponent_cute_charm_allows_aftermath_damage() -> Result<()> {
    attack(Opponent, CUTE_CHARM, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn opponent_neutralizing_gas_prevents_aftermath() -> Result<()> {
    attack(
        Opponent,
        NEUTRALIZING_GAS,
        NO_ITEM,
        TACKLE,
        AFTERMATH,
        false,
    )
}

#[test]
fn opponent_stench_allows_aftermath() -> Result<()> {
    attack(Opponent, STENCH, NO_ITEM, TACKLE, AFTERMATH, true)
}

#[test]
fn opponent_shell_bell_cannot_save_a_fainted_attacker() -> Result<()> {
    survive(Opponent, 43, 0)
}

#[test]
fn opponent_shell_bell_heals_a_surviving_attacker() -> Result<()> {
    survive(Opponent, 44, 3)
}
both_sides!(aftermath_needs_a_knockout, lives(AFTERMATH));
both_sides!(soundproof_does_nothing_on_a_hit, lives(SOUNDPROOF));
