mod activation;
mod binding;
mod history;
mod opening;
mod other_side;
mod pack;
mod precedence;
mod pursuit;
mod recall;
mod replacement;
mod status;
mod style;
mod temporary;
mod transfer;
mod traps;

use crate::support::sides::{battle, play};
use pc_test_suite::prelude::*;

#[test]
fn switching_changes_the_player_lead() -> Result<()> {
    let player = [mon(EEVEE, [GROWL]), mon(PIKACHU, [THUNDERSHOCK])];
    let mut b = Battle::new(player, mon(MAGIKARP, [SPLASH]))?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().species, PIKACHU);
    Ok(())
}

#[test]
fn opponent_can_switch_to_a_specific_slot() -> Result<()> {
    let enemy = [
        mon(EEVEE, [TACKLE]),
        mon(PIKACHU, [GROWL]),
        mon(ABRA, [TELEPORT]),
    ];
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), enemy)?;
    b.turn(SPLASH, switch(3))?;
    assert_eq!(b.opponent().species, ABRA);
    Ok(())
}

#[test]
fn switching_resets_attack_stage() -> Result<()> {
    let mut b = Battle::new(
        [mon(SCYTHER, [SWORDS_DANCE]), mon(EEVEE, [SPLASH])],
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn bench_keeps_damage_after_switch() -> Result<()> {
    let mut b = Battle::new(
        [mon(EEVEE, [SPLASH]), mon(PIKACHU, [SPLASH])],
        mon(MAGIKARP, [TACKLE, SPLASH]),
    )?;
    b.turn(SPLASH, TACKLE)?;
    let damaged = b.player().hp;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.party(Player, 1)?.hp, damaged);
    Ok(())
}

#[test]
fn incoming_ghost_is_immune_to_tackle() -> Result<()> {
    let mut b = Battle::new(
        [mon(EEVEE, [SPLASH]), mon(GASTLY, [LICK])],
        mon(MAGIKARP, [TACKLE]),
    )?;
    b.turn(switch(2), TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn opponent_replaces_a_fainted_lead() -> Result<()> {
    let enemy = [mon(MAGIKARP, [SPLASH]).hp(1), mon(SQUIRTLE, [WATER_GUN])];
    let mut b = Battle::new(mon(EEVEE, [QUICK_ATTACK]), enemy)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.opponent().species, SQUIRTLE);
    Ok(())
}

#[test]
fn player_can_choose_a_replacement_after_a_knockout() -> Result<()> {
    let player = [
        mon(MAGIKARP, [SPLASH]).hp(1),
        mon(SQUIRTLE, [WATER_GUN]),
        mon(EEVEE, [GROWL]),
    ];
    let mut b = Battle::new(player, mon(PIKACHU, [QUICK_ATTACK]))?;
    b.send_in(Player, 3).turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().species, EEVEE);
    Ok(())
}
