use ability::{ARMOR_TAIL, SAP_SIPPER};
use pc_test_suite::prelude::*;

fn target(ability: Ability) -> Mon {
    mon(FARIGIRAF, [TACKLE, SPLASH]).ability(ability)
}

fn attack(movement: Move, ability: Ability, expected: bool) -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [movement]), target(ability))?;
    let t = b.turn(movement, TACKLE)?;
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, expected);
    Ok(())
}

#[test]
fn blocks_aqua_jet() -> Result<()> {
    attack(AQUA_JET, ARMOR_TAIL, false)
}

#[test]
fn aqua_jet_hits_without_armor_tail() -> Result<()> {
    attack(AQUA_JET, SAP_SIPPER, true)
}

#[test]
fn blocks_bullet_punch() -> Result<()> {
    attack(BULLET_PUNCH, ARMOR_TAIL, false)
}

#[test]
fn bullet_punch_hits_without_armor_tail() -> Result<()> {
    attack(BULLET_PUNCH, SAP_SIPPER, true)
}

#[test]
fn blocks_ice_shard() -> Result<()> {
    attack(ICE_SHARD, ARMOR_TAIL, false)
}

#[test]
fn ice_shard_hits_without_armor_tail() -> Result<()> {
    attack(ICE_SHARD, SAP_SIPPER, true)
}

#[test]
fn blocks_mach_punch() -> Result<()> {
    attack(MACH_PUNCH, ARMOR_TAIL, false)
}

#[test]
fn mach_punch_hits_without_armor_tail() -> Result<()> {
    attack(MACH_PUNCH, SAP_SIPPER, true)
}

#[test]
fn blocks_quick_attack() -> Result<()> {
    attack(QUICK_ATTACK, ARMOR_TAIL, false)
}

#[test]
fn quick_attack_hits_without_armor_tail() -> Result<()> {
    attack(QUICK_ATTACK, SAP_SIPPER, true)
}

#[test]
fn blocks_sucker_punch() -> Result<()> {
    attack(SUCKER_PUNCH, ARMOR_TAIL, false)
}

#[test]
fn sucker_punch_hits_without_armor_tail() -> Result<()> {
    attack(SUCKER_PUNCH, SAP_SIPPER, true)
}

#[test]
fn blocks_extremespeed() -> Result<()> {
    attack(EXTREMESPEED, ARMOR_TAIL, false)
}

#[test]
fn extremespeed_hits_without_armor_tail() -> Result<()> {
    attack(EXTREMESPEED, SAP_SIPPER, true)
}

fn bypass(user: Ability, expected: bool) -> Result<()> {
    let mut b = Battle::new(
        target(ARMOR_TAIL),
        mon(GYARADOS, [QUICK_ATTACK]).ability(user),
    )?;
    let t = b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(t.after.player.hp < t.before.player.hp, expected);
    Ok(())
}

#[test]
fn mold_breaker_bypasses_armor_tail() -> Result<()> {
    bypass(ability::MOLD_BREAKER, true)
}

#[test]
fn moxie_cannot_bypass_armor_tail() -> Result<()> {
    bypass(ability::MOXIE, false)
}

// Farigiraf is part Dark in this game. Conversion removes the second protection.
fn status(ability: Ability, user: Ability, expected: i8) -> Result<()> {
    let mut b = Battle::new(
        mon(FARIGIRAF, [CONVERSION, SPLASH]).ability(ability),
        mon(MURKROW, [SPLASH, SCREECH]).ability(user),
    )?;
    b.choose_move(SPLASH).turn(CONVERSION, SPLASH)?;
    assert_eq!(b.player().types, [types::NORMAL; 2]);
    let t = b.roll_in(100, 0).turn(SPLASH, SCREECH)?;
    assert_eq!(t.after.player.stage(Defense), expected);
    Ok(())
}

#[test]
fn blocks_a_boosted_status_move() -> Result<()> {
    status(ARMOR_TAIL, ability::PRANKSTER, 0)
}

#[test]
fn permits_an_ordinary_status_move() -> Result<()> {
    status(ARMOR_TAIL, ability::INSOMNIA, -2)
}

#[test]
fn a_boosted_status_move_hits_without_armor_tail() -> Result<()> {
    status(SAP_SIPPER, ability::PRANKSTER, -2)
}

#[test]
fn an_ordinary_status_move_hits_without_armor_tail() -> Result<()> {
    status(SAP_SIPPER, ability::INSOMNIA, -2)
}

fn claw(roll: u8, first: Side) -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [TACKLE]).item(item::QUICK_CLAW),
        target(ARMOR_TAIL),
    )?;
    let t = b.roll_in(100, roll).turn(TACKLE, SPLASH)?;
    assert_eq!(t.first, first);
    assert_eq!(t.order.unwrap().priority(Player), 0);
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn an_active_quick_claw_does_not_trigger_armor_tail() -> Result<()> {
    claw(19, Player)
}

#[test]
fn an_inactive_quick_claw_does_not_trigger_armor_tail() -> Result<()> {
    claw(20, Opponent)
}

#[test]
fn a_normal_hit_still_damages_farigiraf() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), target(ARMOR_TAIL))?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn protect_still_protects_its_user() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [PROTECT]), target(ARMOR_TAIL))?;
    let t = b.turn(PROTECT, TACKLE)?;
    assert_eq!(t.after.player.hp, t.before.player.hp);
    Ok(())
}

#[test]
fn a_block_does_not_refund_priority_pp() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [QUICK_ATTACK]), target(ARMOR_TAIL))?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        t.before.player.pp(QUICK_ATTACK) - t.after.player.pp(QUICK_ATTACK),
        1
    );
    Ok(())
}

#[test]
fn a_direct_hit_also_costs_one_pp() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [QUICK_ATTACK]), target(SAP_SIPPER))?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        t.before.player.pp(QUICK_ATTACK) - t.after.player.pp(QUICK_ATTACK),
        1
    );
    Ok(())
}
