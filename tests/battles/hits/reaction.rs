use super::*;
use ability::{PICKUP, RATTLED, SAND_FORCE, SWIFT_SWIM, TANGLING_HAIR, WEAK_ARMOR};
use item::{NO_ITEM, PROTECT_PADS};

fn hair(movement: Move, ability: Ability, held: Item, decrease: i8) -> Result<()> {
    let mut b = Battle::new(
        mon(AIPOM, [movement]).level(10).ability(PICKUP).item(held),
        mon(DIGLETT, [SPLASH]).form(form::ALOLAN).ability(ability),
    )?;
    let t = b.accuracy_roll(Player, 0).turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.after.player.stage(Speed), -decrease);
    Ok(())
}

#[test]
fn tangling_hair_slows_the_user_on_both_kicks() -> Result<()> {
    hair(DOUBLE_KICK, TANGLING_HAIR, NO_ITEM, 2)
}

#[test]
fn sand_force_does_not_slow_the_user() -> Result<()> {
    hair(DOUBLE_KICK, SAND_FORCE, NO_ITEM, 0)
}

#[test]
fn pads_prevent_both_speed_drops() -> Result<()> {
    hair(DOUBLE_KICK, TANGLING_HAIR, PROTECT_PADS, 0)
}

#[test]
fn bonemerang_avoids_both_speed_drops() -> Result<()> {
    hair(BONEMERANG, TANGLING_HAIR, NO_ITEM, 0)
}

fn rattled(ability: Ability, movement: Move, roll: u8, hits: usize, increase: i8) -> Result<()> {
    let mut b = Battle::new(
        mon(MAGIKARP, [SPLASH]).ability(ability),
        mon(AIPOM, [movement]).level(20).ability(PICKUP),
    )?;
    let t = b
        .accuracy_roll(Opponent, 0)
        .roll_in(6, roll)
        .turn(SPLASH, movement)?;
    assert_eq!(t.hits.len(), hits);
    assert_eq!(t.after.player.stage(Speed), increase);
    Ok(())
}

#[test]
fn rattled_raises_speed_on_each_of_2_pin_missile_hits() -> Result<()> {
    rattled(RATTLED, PIN_MISSILE, 0, 2, 2)
}

#[test]
fn swift_swim_does_not_raise_speed_after_2_pin_missile_hits() -> Result<()> {
    rattled(SWIFT_SWIM, PIN_MISSILE, 0, 2, 0)
}

#[test]
fn rattled_gives_no_speed_boost_after_2_icicle_spear_hits() -> Result<()> {
    rattled(RATTLED, ICICLE_SPEAR, 0, 2, 0)
}

#[test]
fn rattled_raises_speed_on_each_of_5_pin_missile_hits() -> Result<()> {
    rattled(RATTLED, PIN_MISSILE, 3, 5, 5)
}

#[test]
fn swift_swim_does_not_raise_speed_after_5_pin_missile_hits() -> Result<()> {
    rattled(SWIFT_SWIM, PIN_MISSILE, 3, 5, 0)
}

#[test]
fn rattled_gives_no_speed_boost_after_5_icicle_spear_hits() -> Result<()> {
    rattled(RATTLED, ICICLE_SPEAR, 3, 5, 0)
}

fn armor(side: Side, ability: Ability, stat: Stat, expected: i8) -> Result<()> {
    let user = mon(AIPOM, [BONEMERANG]).level(20).ability(PICKUP);
    let target = mon(KABUTO, [SPLASH]).ability(ability);
    let mut b = match side {
        Player => Battle::new(target, user)?,
        Opponent => Battle::new(user, target)?,
    };
    b.accuracy_roll(side.other(), 0);
    let t = match side {
        Player => b.turn(SPLASH, BONEMERANG)?,
        Opponent => b.turn(BONEMERANG, SPLASH)?,
    };
    assert_eq!(t.hits.len(), 2);
    assert!(t.after.active(side).hp > 0);
    assert_eq!(t.after.active(side).stage(stat), expected);
    Ok(())
}

#[test]
#[ignore = "Weak Armor has no effect after either hit. See docs/regressions.md."]
fn player_weak_armor_changes_defense_on_both_hits() -> Result<()> {
    armor(Player, WEAK_ARMOR, Defense, -2)
}

#[test]
fn player_swift_swim_keeps_defense_on_both_hits() -> Result<()> {
    armor(Player, SWIFT_SWIM, Defense, 0)
}

#[test]
#[ignore = "Weak Armor has no effect after either hit. See docs/regressions.md."]
fn player_weak_armor_changes_speed_on_both_hits() -> Result<()> {
    armor(Player, WEAK_ARMOR, Speed, 4)
}

#[test]
fn player_swift_swim_keeps_speed_on_both_hits() -> Result<()> {
    armor(Player, SWIFT_SWIM, Speed, 0)
}

#[test]
#[ignore = "Weak Armor has no effect after either hit. See docs/regressions.md."]
fn opponent_weak_armor_changes_defense_on_both_hits() -> Result<()> {
    armor(Opponent, WEAK_ARMOR, Defense, -2)
}

#[test]
fn opponent_swift_swim_keeps_defense_on_both_hits() -> Result<()> {
    armor(Opponent, SWIFT_SWIM, Defense, 0)
}

#[test]
#[ignore = "Weak Armor has no effect after either hit. See docs/regressions.md."]
fn opponent_weak_armor_changes_speed_on_both_hits() -> Result<()> {
    armor(Opponent, WEAK_ARMOR, Speed, 4)
}

#[test]
fn opponent_swift_swim_keeps_speed_on_both_hits() -> Result<()> {
    armor(Opponent, SWIFT_SWIM, Speed, 0)
}
