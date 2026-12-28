use super::*;
use ability::{IRON_BARBS, MAGIC_GUARD, PICKUP, SLUSH_RUSH};
use item::{NO_ITEM, PROTECT_PADS, ROCKY_HELMET};

fn defender(ability: Ability, item: Item) -> Mon {
    mon(SANDSLASH, [SPLASH, SUBSTITUTE])
        .form(form::ALOLAN)
        .ability(ability)
        .item(item)
}

fn contact(
    movement: Move,
    ability: Ability,
    held: Item,
    protection: Item,
    times: u16,
) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [movement])
            .level(25)
            .ability(PICKUP)
            .item(protection),
        defender(ability, held),
    )?;
    b.accuracy_roll(Player, 0);
    let hits = if movement == FURY_STRIKES || movement == ICICLE_SPEAR {
        b.roll_in(6, 3);
        5
    } else {
        2
    };
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), hits);
    let hp = t.before.player.max_hp;
    let barbs = if ability == IRON_BARBS { hp / 8 } else { 0 };
    let helmet = if held == ROCKY_HELMET { hp / 6 } else { 0 };
    assert_eq!(hp - t.after.player.hp, times * (barbs + helmet));
    assert_eq!(t.after.player.item, protection);
    assert_eq!(t.after.opponent.item, held);
    Ok(())
}

#[test]
fn double_kick_triggers_iron_barbs_twice() -> Result<()> {
    contact(DOUBLE_KICK, IRON_BARBS, NO_ITEM, NO_ITEM, 2)
}

#[test]
fn bonemerang_does_not_trigger_iron_barbs() -> Result<()> {
    contact(BONEMERANG, IRON_BARBS, NO_ITEM, NO_ITEM, 0)
}

#[test]
fn pads_stop_iron_barbs_on_both_kicks() -> Result<()> {
    contact(DOUBLE_KICK, IRON_BARBS, NO_ITEM, PROTECT_PADS, 0)
}

#[test]
fn double_kick_triggers_rocky_helmet_twice() -> Result<()> {
    contact(DOUBLE_KICK, SLUSH_RUSH, ROCKY_HELMET, NO_ITEM, 2)
}

#[test]
fn bonemerang_does_not_trigger_rocky_helmet() -> Result<()> {
    contact(BONEMERANG, SLUSH_RUSH, ROCKY_HELMET, NO_ITEM, 0)
}

#[test]
fn pads_stop_rocky_helmet_on_both_kicks() -> Result<()> {
    contact(DOUBLE_KICK, SLUSH_RUSH, ROCKY_HELMET, PROTECT_PADS, 0)
}

#[test]
fn double_kick_triggers_both_effects_twice() -> Result<()> {
    contact(DOUBLE_KICK, IRON_BARBS, ROCKY_HELMET, NO_ITEM, 2)
}

#[test]
fn bonemerang_does_not_trigger_both_effects() -> Result<()> {
    contact(BONEMERANG, IRON_BARBS, ROCKY_HELMET, NO_ITEM, 0)
}

#[test]
fn pads_stop_both_effects_on_both_kicks() -> Result<()> {
    contact(DOUBLE_KICK, IRON_BARBS, ROCKY_HELMET, PROTECT_PADS, 0)
}

#[test]
fn fury_strikes_triggers_iron_barbs_five_times() -> Result<()> {
    contact(FURY_STRIKES, IRON_BARBS, NO_ITEM, NO_ITEM, 5)
}

#[test]
fn icicle_spear_does_not_trigger_iron_barbs() -> Result<()> {
    contact(ICICLE_SPEAR, IRON_BARBS, NO_ITEM, NO_ITEM, 0)
}

#[test]
fn fury_strikes_triggers_rocky_helmet_five_times() -> Result<()> {
    contact(FURY_STRIKES, SLUSH_RUSH, ROCKY_HELMET, NO_ITEM, 5)
}

#[test]
fn icicle_spear_does_not_trigger_rocky_helmet() -> Result<()> {
    contact(ICICLE_SPEAR, SLUSH_RUSH, ROCKY_HELMET, NO_ITEM, 0)
}

fn interrupt(
    side: Side,
    ability: Ability,
    held: Item,
    guard: Ability,
    pads: Item,
    loss: bool,
) -> Result<()> {
    let attacker = if guard == MAGIC_GUARD {
        mon(CLEFABLE, [DOUBLE_KICK])
    } else {
        mon(AIPOM, [DOUBLE_KICK])
    }
    .level(25)
    .ability(guard)
    .item(pads)
    .hp(1);
    let target = defender(ability, held);
    let mut b = match side {
        Player => Battle::new(attacker, target)?,
        Opponent => Battle::new(target, attacker)?,
    };
    let t = match side {
        Player => b.turn(DOUBLE_KICK, SPLASH)?,
        Opponent => b.turn(SPLASH, DOUBLE_KICK)?,
    };
    assert_eq!(t.hits_by(side).count(), if loss { 1 } else { 2 });
    assert_eq!(t.after.active(side).hp, u16::from(!loss));
    Ok(())
}

#[test]
fn player_faints_from_iron_barbs_after_one_kick() -> Result<()> {
    interrupt(Player, IRON_BARBS, NO_ITEM, PICKUP, NO_ITEM, true)
}

#[test]
fn player_with_pads_survives_iron_barbs_for_both_kicks() -> Result<()> {
    interrupt(Player, IRON_BARBS, NO_ITEM, PICKUP, PROTECT_PADS, false)
}

#[test]
fn player_with_magic_guard_survives_iron_barbs_for_both_kicks() -> Result<()> {
    interrupt(Player, IRON_BARBS, NO_ITEM, MAGIC_GUARD, NO_ITEM, false)
}

#[test]
fn opponent_faints_from_iron_barbs_after_one_kick() -> Result<()> {
    interrupt(Opponent, IRON_BARBS, NO_ITEM, PICKUP, NO_ITEM, true)
}

#[test]
fn opponent_with_pads_survives_iron_barbs_for_both_kicks() -> Result<()> {
    interrupt(Opponent, IRON_BARBS, NO_ITEM, PICKUP, PROTECT_PADS, false)
}

#[test]
fn opponent_with_magic_guard_survives_iron_barbs_for_both_kicks() -> Result<()> {
    interrupt(Opponent, IRON_BARBS, NO_ITEM, MAGIC_GUARD, NO_ITEM, false)
}

#[test]
fn player_faints_from_rocky_helmet_after_one_kick() -> Result<()> {
    interrupt(Player, SLUSH_RUSH, ROCKY_HELMET, PICKUP, NO_ITEM, true)
}

#[test]
fn player_with_pads_survives_rocky_helmet_for_both_kicks() -> Result<()> {
    interrupt(
        Player,
        SLUSH_RUSH,
        ROCKY_HELMET,
        PICKUP,
        PROTECT_PADS,
        false,
    )
}

#[test]
fn player_with_magic_guard_survives_rocky_helmet_for_both_kicks() -> Result<()> {
    interrupt(
        Player,
        SLUSH_RUSH,
        ROCKY_HELMET,
        MAGIC_GUARD,
        NO_ITEM,
        false,
    )
}

#[test]
fn opponent_faints_from_rocky_helmet_after_one_kick() -> Result<()> {
    interrupt(Opponent, SLUSH_RUSH, ROCKY_HELMET, PICKUP, NO_ITEM, true)
}

#[test]
fn opponent_with_pads_survives_rocky_helmet_for_both_kicks() -> Result<()> {
    interrupt(
        Opponent,
        SLUSH_RUSH,
        ROCKY_HELMET,
        PICKUP,
        PROTECT_PADS,
        false,
    )
}

#[test]
fn opponent_with_magic_guard_survives_rocky_helmet_for_both_kicks() -> Result<()> {
    interrupt(
        Opponent,
        SLUSH_RUSH,
        ROCKY_HELMET,
        MAGIC_GUARD,
        NO_ITEM,
        false,
    )
}

fn shield(ability: Ability, held: Item, setup: Move, level: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, SEISMIC_TOSS]).level(level),
        defender(ability, held),
    )?;
    b.turn(SPLASH, setup)?;
    let t = b.turn(SEISMIC_TOSS, SPLASH)?;
    let hit = t.hits[0];
    let shielded = setup == SUBSTITUTE;
    assert_eq!(hit.hit_substitute, shielded);
    assert_eq!(hit.substitute_after > 0, shielded && level == 20);
    let hp = t.before.player.max_hp;
    let cost = if shielded {
        0
    } else if held == ROCKY_HELMET {
        hp / 6
    } else {
        hp / 8
    };
    assert_eq!(hp - t.after.player.hp, cost);
    Ok(())
}

#[test]
fn an_intact_substitute_prevents_iron_barbs() -> Result<()> {
    shield(IRON_BARBS, NO_ITEM, SUBSTITUTE, 20)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn a_broken_substitute_prevents_iron_barbs() -> Result<()> {
    shield(IRON_BARBS, NO_ITEM, SUBSTITUTE, 50)
}

#[test]
fn seismic_toss_triggers_iron_barbs_without_a_substitute() -> Result<()> {
    shield(IRON_BARBS, NO_ITEM, SPLASH, 50)
}

#[test]
fn an_intact_substitute_prevents_rocky_helmet() -> Result<()> {
    shield(SLUSH_RUSH, ROCKY_HELMET, SUBSTITUTE, 20)
}

#[test]
#[ignore = "The game uses the remaining substitute instead of the target of the hit. See docs/regressions.md."]
fn a_broken_substitute_prevents_rocky_helmet() -> Result<()> {
    shield(SLUSH_RUSH, ROCKY_HELMET, SUBSTITUTE, 50)
}

#[test]
fn seismic_toss_triggers_rocky_helmet_without_a_substitute() -> Result<()> {
    shield(SLUSH_RUSH, ROCKY_HELMET, SPLASH, 50)
}
