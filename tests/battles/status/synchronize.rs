mod rolls;

use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};
use ability::{MAGIC_GUARD, NO_GUARD, POISON_POINT, SYNCHRONIZE};
use item::{FLAME_ORB, LUM_BERRY, NO_ITEM, TOXIC_ORB};

fn setup(side: Side, ability: Ability, item: Item, attack: Move) -> Result<Battle> {
    let user = mon(ABRA, [SPLASH]).ability(ability).item(item);
    let attacker = mon(MACHOP, [SUBSTITUTE, attack])
        .level(25)
        .ability(NO_GUARD);
    battle(side, user, attacker)
}

fn substitute(
    side: Side,
    attack: Move,
    ability: Ability,
    status: Status,
    returned: Status,
) -> Result<()> {
    let mut b = setup(side, ability, NO_ITEM, attack)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.after.active(side).status, status);
    assert!(t.after.active(side.other()).behind_substitute());
    assert_eq!(t.after.active(side.other()).status, returned);
    Ok(())
}

fn berry(side: Side, attack: Move, ability: Ability, returned: Status) -> Result<()> {
    let mut b = setup(side, ability, LUM_BERRY, attack)?;
    let t = play(&mut b, side, SPLASH, attack)?;
    let holder = t.after.active(side);
    assert_eq!(holder.item, NO_ITEM);
    assert_eq!(holder.status, Healthy);
    assert_eq!(t.after.active(side.other()).status, returned);
    Ok(())
}

fn effect(
    side: Side,
    attack: Move,
    ability: Ability,
    status: Status,
    returned: Status,
) -> Result<()> {
    let mut b = setup(side, ability, NO_ITEM, attack)?;
    if attack == SING {
        b.roll_in(3, 0);
    } else {
        b.roll_in(100, 0);
    }
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).status, status);
    assert_eq!(t.after.active(side.other()).status, returned);
    Ok(())
}

fn orb(side: Side, item: Item, ability: Ability, status: Status) -> Result<()> {
    let mut b = setup(side, ability, item, SPLASH)?;
    b.optional_roll_in(10, 2);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.before_residual.active(side).status, Healthy);
    assert_eq!(t.after.active(side).status, status);
    assert_eq!(t.after.active(side.other()).status, Healthy);
    Ok(())
}

fn point(side: Side, ability: Ability, target: Species, returned: Status) -> Result<()> {
    let user = mon(ABRA, [TACKLE]).ability(ability);
    let mut b = battle(side, user, mon(target, [SPLASH]).ability(POISON_POINT))?;
    b.roll_in(10, 2).accuracy_roll(side, 0);
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.after.active(side).status, Poison);
    assert_eq!(t.after.active(side.other()).status, returned);
    Ok(())
}

#[test]
fn player_synchronize_returns_burn_through_a_substitute() -> Result<()> {
    substitute(Player, WILL_O_WISP, SYNCHRONIZE, Burn, Burn)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_burn_before_lum_berry() -> Result<()> {
    berry(Player, WILL_O_WISP, SYNCHRONIZE, Burn)
}

#[test]
#[ignore = "Synchronize fails to return the status through a substitute. See docs/regressions.md."]
fn player_synchronize_returns_paralysis_through_a_substitute() -> Result<()> {
    substitute(Player, GLARE, SYNCHRONIZE, Paralysis, Paralysis)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_paralysis_before_lum_berry() -> Result<()> {
    berry(Player, GLARE, SYNCHRONIZE, Paralysis)
}

#[test]
#[ignore = "Synchronize fails to return the status through a substitute. See docs/regressions.md."]
fn player_synchronize_returns_poison_through_a_substitute() -> Result<()> {
    substitute(Player, POISONPOWDER, SYNCHRONIZE, Poison, Poison)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_poison_before_lum_berry() -> Result<()> {
    berry(Player, POISONPOWDER, SYNCHRONIZE, Poison)
}

#[test]
fn player_synchronize_returns_bad_poison_through_a_substitute() -> Result<()> {
    substitute(Player, TOXIC, SYNCHRONIZE, Toxic, Toxic)
}

#[test]
fn player_synchronize_returns_bad_poison_before_lum_berry() -> Result<()> {
    berry(Player, TOXIC, SYNCHRONIZE, Toxic)
}

#[test]
fn player_synchronize_returns_the_effect_of_poison_jab() -> Result<()> {
    effect(Player, POISON_JAB, SYNCHRONIZE, Poison, Poison)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_the_effect_of_thunderbolt() -> Result<()> {
    effect(Player, THUNDERBOLT, SYNCHRONIZE, Paralysis, Paralysis)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_the_effect_of_ember() -> Result<()> {
    effect(Player, EMBER, SYNCHRONIZE, Burn, Burn)
}

#[test]
fn player_synchronize_does_not_return_the_effect_of_ice_beam() -> Result<()> {
    effect(Player, ICE_BEAM, SYNCHRONIZE, Freeze, Healthy)
}

#[test]
fn player_synchronize_does_not_return_the_effect_of_sing() -> Result<()> {
    effect(Player, SING, SYNCHRONIZE, Sleep(2), Healthy)
}

#[test]
fn player_synchronize_keeps_toxic_orb_on_one_side() -> Result<()> {
    orb(Player, TOXIC_ORB, SYNCHRONIZE, Toxic)
}

#[test]
fn player_synchronize_keeps_flame_orb_on_one_side() -> Result<()> {
    orb(Player, FLAME_ORB, SYNCHRONIZE, Burn)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_poison_to_seadra() -> Result<()> {
    point(Player, SYNCHRONIZE, SEADRA, Poison)
}

#[test]
fn player_synchronize_cannot_return_poison_to_nidorino() -> Result<()> {
    point(Player, SYNCHRONIZE, NIDORINO, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_burn_through_a_substitute() -> Result<()> {
    substitute(Player, WILL_O_WISP, MAGIC_GUARD, Burn, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_burn_before_lum_berry() -> Result<()> {
    berry(Player, WILL_O_WISP, MAGIC_GUARD, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_paralysis_through_a_substitute() -> Result<()> {
    substitute(Player, GLARE, MAGIC_GUARD, Paralysis, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_paralysis_before_lum_berry() -> Result<()> {
    berry(Player, GLARE, MAGIC_GUARD, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_poison_through_a_substitute() -> Result<()> {
    substitute(Player, POISONPOWDER, MAGIC_GUARD, Poison, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_poison_before_lum_berry() -> Result<()> {
    berry(Player, POISONPOWDER, MAGIC_GUARD, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_bad_poison_through_a_substitute() -> Result<()> {
    substitute(Player, TOXIC, MAGIC_GUARD, Toxic, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_bad_poison_before_lum_berry() -> Result<()> {
    berry(Player, TOXIC, MAGIC_GUARD, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_the_effect_of_poison_jab() -> Result<()> {
    effect(Player, POISON_JAB, MAGIC_GUARD, Poison, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_the_effect_of_thunderbolt() -> Result<()> {
    effect(Player, THUNDERBOLT, MAGIC_GUARD, Paralysis, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_the_effect_of_ember() -> Result<()> {
    effect(Player, EMBER, MAGIC_GUARD, Burn, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_the_effect_of_ice_beam() -> Result<()> {
    effect(Player, ICE_BEAM, MAGIC_GUARD, Freeze, Healthy)
}

#[test]
fn player_magic_guard_does_not_return_the_effect_of_sing() -> Result<()> {
    effect(Player, SING, MAGIC_GUARD, Sleep(2), Healthy)
}

#[test]
fn player_magic_guard_keeps_toxic_orb_on_one_side() -> Result<()> {
    orb(Player, TOXIC_ORB, MAGIC_GUARD, Toxic)
}

#[test]
fn player_magic_guard_keeps_flame_orb_on_one_side() -> Result<()> {
    orb(Player, FLAME_ORB, MAGIC_GUARD, Burn)
}

#[test]
fn player_magic_guard_does_not_return_poison_to_seadra() -> Result<()> {
    point(Player, MAGIC_GUARD, SEADRA, Healthy)
}

#[test]
fn player_magic_guard_cannot_return_poison_to_nidorino() -> Result<()> {
    point(Player, MAGIC_GUARD, NIDORINO, Healthy)
}

#[test]
#[ignore = "Synchronize fails to return the status through a substitute. See docs/regressions.md."]
fn opponent_synchronize_returns_burn_through_a_substitute() -> Result<()> {
    substitute(Opponent, WILL_O_WISP, SYNCHRONIZE, Burn, Burn)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_burn_before_lum_berry() -> Result<()> {
    berry(Opponent, WILL_O_WISP, SYNCHRONIZE, Burn)
}

#[test]
fn opponent_synchronize_returns_paralysis_through_a_substitute() -> Result<()> {
    substitute(Opponent, GLARE, SYNCHRONIZE, Paralysis, Paralysis)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_paralysis_before_lum_berry() -> Result<()> {
    berry(Opponent, GLARE, SYNCHRONIZE, Paralysis)
}

#[test]
#[ignore = "Synchronize fails to return the status through a substitute. See docs/regressions.md."]
fn opponent_synchronize_returns_poison_through_a_substitute() -> Result<()> {
    substitute(Opponent, POISONPOWDER, SYNCHRONIZE, Poison, Poison)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_poison_before_lum_berry() -> Result<()> {
    berry(Opponent, POISONPOWDER, SYNCHRONIZE, Poison)
}

#[test]
#[ignore = "Synchronize fails to return the status through a substitute. See docs/regressions.md."]
fn opponent_synchronize_returns_bad_poison_through_a_substitute() -> Result<()> {
    substitute(Opponent, TOXIC, SYNCHRONIZE, Toxic, Toxic)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_bad_poison_before_lum_berry() -> Result<()> {
    berry(Opponent, TOXIC, SYNCHRONIZE, Toxic)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_the_effect_of_poison_jab() -> Result<()> {
    effect(Opponent, POISON_JAB, SYNCHRONIZE, Poison, Poison)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_the_effect_of_thunderbolt() -> Result<()> {
    effect(Opponent, THUNDERBOLT, SYNCHRONIZE, Paralysis, Paralysis)
}

#[test]
fn opponent_synchronize_returns_the_effect_of_ember() -> Result<()> {
    effect(Opponent, EMBER, SYNCHRONIZE, Burn, Burn)
}

#[test]
fn opponent_synchronize_does_not_return_the_effect_of_ice_beam() -> Result<()> {
    effect(Opponent, ICE_BEAM, SYNCHRONIZE, Freeze, Healthy)
}

#[test]
fn opponent_synchronize_does_not_return_the_effect_of_sing() -> Result<()> {
    effect(Opponent, SING, SYNCHRONIZE, Sleep(2), Healthy)
}

#[test]
fn opponent_synchronize_keeps_toxic_orb_on_one_side() -> Result<()> {
    orb(Opponent, TOXIC_ORB, SYNCHRONIZE, Toxic)
}

#[test]
fn opponent_synchronize_keeps_flame_orb_on_one_side() -> Result<()> {
    orb(Opponent, FLAME_ORB, SYNCHRONIZE, Burn)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_poison_to_seadra() -> Result<()> {
    point(Opponent, SYNCHRONIZE, SEADRA, Poison)
}

#[test]
fn opponent_synchronize_cannot_return_poison_to_nidorino() -> Result<()> {
    point(Opponent, SYNCHRONIZE, NIDORINO, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_burn_through_a_substitute() -> Result<()> {
    substitute(Opponent, WILL_O_WISP, MAGIC_GUARD, Burn, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_burn_before_lum_berry() -> Result<()> {
    berry(Opponent, WILL_O_WISP, MAGIC_GUARD, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_paralysis_through_a_substitute() -> Result<()> {
    substitute(Opponent, GLARE, MAGIC_GUARD, Paralysis, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_paralysis_before_lum_berry() -> Result<()> {
    berry(Opponent, GLARE, MAGIC_GUARD, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_poison_through_a_substitute() -> Result<()> {
    substitute(Opponent, POISONPOWDER, MAGIC_GUARD, Poison, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_poison_before_lum_berry() -> Result<()> {
    berry(Opponent, POISONPOWDER, MAGIC_GUARD, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_bad_poison_through_a_substitute() -> Result<()> {
    substitute(Opponent, TOXIC, MAGIC_GUARD, Toxic, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_bad_poison_before_lum_berry() -> Result<()> {
    berry(Opponent, TOXIC, MAGIC_GUARD, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_the_effect_of_poison_jab() -> Result<()> {
    effect(Opponent, POISON_JAB, MAGIC_GUARD, Poison, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_the_effect_of_thunderbolt() -> Result<()> {
    effect(Opponent, THUNDERBOLT, MAGIC_GUARD, Paralysis, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_the_effect_of_ember() -> Result<()> {
    effect(Opponent, EMBER, MAGIC_GUARD, Burn, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_the_effect_of_ice_beam() -> Result<()> {
    effect(Opponent, ICE_BEAM, MAGIC_GUARD, Freeze, Healthy)
}

#[test]
fn opponent_magic_guard_does_not_return_the_effect_of_sing() -> Result<()> {
    effect(Opponent, SING, MAGIC_GUARD, Sleep(2), Healthy)
}

#[test]
fn opponent_magic_guard_keeps_toxic_orb_on_one_side() -> Result<()> {
    orb(Opponent, TOXIC_ORB, MAGIC_GUARD, Toxic)
}

#[test]
fn opponent_magic_guard_keeps_flame_orb_on_one_side() -> Result<()> {
    orb(Opponent, FLAME_ORB, MAGIC_GUARD, Burn)
}

#[test]
fn opponent_magic_guard_does_not_return_poison_to_seadra() -> Result<()> {
    point(Opponent, MAGIC_GUARD, SEADRA, Healthy)
}

#[test]
fn opponent_magic_guard_cannot_return_poison_to_nidorino() -> Result<()> {
    point(Opponent, MAGIC_GUARD, NIDORINO, Healthy)
}
