use super::*;
use ability::{CLEAR_BODY, LIQUID_OOZE, MAGIC_GUARD, SYNCHRONIZE};
use item::{BIG_ROOT, NO_ITEM};

// Tentacool has 115 HP. The seed can remove at most 14 HP in one turn.
fn hp(
    side: Side,
    item: Item,
    ability: Ability,
    other: Ability,
    start: u16,
    remaining: u16,
    expected: u16,
) -> Result<()> {
    let user = mon(ABRA, [LEECH_SEED])
        .ability(ability)
        .item(item)
        .hp(start);
    let target = mon(TENTACOOL, [SPLASH]).ability(other).hp(remaining);
    let mut b = battle(side, user, target)?;
    b.accuracy_roll(side, 89);
    let t = play(&mut b, side, LEECH_SEED, SPLASH)?;
    let before = t.before_residual.active(side.other());
    assert!(before.seeded());
    assert_eq!(before.max_hp, 115);
    assert_eq!(before.hp, remaining);
    assert_eq!(
        t.after.active(side.other()).hp,
        remaining.saturating_sub(14)
    );
    assert_eq!(t.after.active(side).hp, expected);
    assert_eq!(t.after.active(side).item, item);
    Ok(())
}

fn recipient(side: Side, source_item: Item, next_item: Item, expected: u16) -> Result<()> {
    let team = [
        mon(MEW, [LEECH_SEED]).item(source_item),
        mon(EEVEE, [SPLASH]).hp(30).item(next_item),
    ];
    let target = mon(TENTACOOL, [SPLASH]).ability(CLEAR_BODY);
    let mut b = battle(side, team, target)?;
    b.accuracy_roll(side, 0);
    play(&mut b, side, LEECH_SEED, SPLASH)?;
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.before_residual.active(side).slot, 2);
    assert_eq!(t.before_residual.active(side).hp, 30);
    assert_eq!(t.after.active(side.other()).hp, 87);
    assert_eq!(t.after.active(side).hp, expected);
    Ok(())
}

fn barrier(side: Side, target: Mon, setup: Move, seeded: bool) -> Result<()> {
    let user = mon(MACHOP, [LEECH_SEED])
        .level(25)
        .hp(40)
        .ability(ability::NO_GUARD);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, LEECH_SEED, setup)?;
    let other = t.after.active(side.other());
    assert_eq!(other.seeded(), seeded);
    assert_eq!(other.hp, t.after_first.active(side.other()).hp);
    assert_eq!(t.after.active(side).hp, 40);
    Ok(())
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_a_healthy_target_supplies_fourteen_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 115, 54)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_big_root_increases_recovery_to_eighteen() -> Result<()> {
    hp(Player, BIG_ROOT, SYNCHRONIZE, CLEAR_BODY, 40, 115, 58)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_liquid_ooze_removes_fourteen_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 40, 115, 26)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_big_root_increases_ooze_damage_to_eighteen() -> Result<()> {
    hp(Player, BIG_ROOT, SYNCHRONIZE, LIQUID_OOZE, 40, 115, 22)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_magic_guard_stops_liquid_ooze() -> Result<()> {
    hp(Player, NO_ITEM, MAGIC_GUARD, LIQUID_OOZE, 40, 115, 40)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_magic_guard_allows_seed_recovery() -> Result<()> {
    hp(Player, NO_ITEM, MAGIC_GUARD, CLEAR_BODY, 40, 115, 54)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_recovery_uses_the_last_eight_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 8, 48)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_recovery_uses_the_last_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 1, 41)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_ooze_uses_the_last_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 40, 1, 39)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_big_root_applies_to_the_last_eight_hp() -> Result<()> {
    hp(Player, BIG_ROOT, SYNCHRONIZE, CLEAR_BODY, 40, 8, 50)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_liquid_ooze_hurts_at_full_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 100, 115, 86)
}

#[test]
fn player_clear_body_keeps_the_user_at_full_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 100, 115, 100)
}

#[test]
fn player_recovery_stops_at_max_hp() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 98, 115, 100)
}

#[test]
fn player_one_hp_cannot_survive_liquid_ooze() -> Result<()> {
    hp(Player, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 1, 115, 0)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_the_replacement_uses_its_own_big_root() -> Result<()> {
    recipient(Player, NO_ITEM, BIG_ROOT, 48)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn player_the_replacement_cannot_use_the_previous_big_root() -> Result<()> {
    recipient(Player, BIG_ROOT, NO_ITEM, 44)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_a_healthy_target_supplies_fourteen_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 115, 54)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_big_root_increases_recovery_to_eighteen() -> Result<()> {
    hp(Opponent, BIG_ROOT, SYNCHRONIZE, CLEAR_BODY, 40, 115, 58)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_liquid_ooze_removes_fourteen_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 40, 115, 26)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_big_root_increases_ooze_damage_to_eighteen() -> Result<()> {
    hp(Opponent, BIG_ROOT, SYNCHRONIZE, LIQUID_OOZE, 40, 115, 22)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_magic_guard_stops_liquid_ooze() -> Result<()> {
    hp(Opponent, NO_ITEM, MAGIC_GUARD, LIQUID_OOZE, 40, 115, 40)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_magic_guard_allows_seed_recovery() -> Result<()> {
    hp(Opponent, NO_ITEM, MAGIC_GUARD, CLEAR_BODY, 40, 115, 54)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_recovery_uses_the_last_eight_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 8, 48)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_recovery_uses_the_last_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 40, 1, 41)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_ooze_uses_the_last_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 40, 1, 39)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_big_root_applies_to_the_last_eight_hp() -> Result<()> {
    hp(Opponent, BIG_ROOT, SYNCHRONIZE, CLEAR_BODY, 40, 8, 50)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_liquid_ooze_hurts_at_full_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 100, 115, 86)
}

#[test]
fn opponent_clear_body_keeps_the_user_at_full_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 100, 115, 100)
}

#[test]
fn opponent_recovery_stops_at_max_hp() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, CLEAR_BODY, 98, 115, 100)
}

#[test]
fn opponent_one_hp_cannot_survive_liquid_ooze() -> Result<()> {
    hp(Opponent, NO_ITEM, SYNCHRONIZE, LIQUID_OOZE, 1, 115, 0)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_the_replacement_uses_its_own_big_root() -> Result<()> {
    recipient(Opponent, NO_ITEM, BIG_ROOT, 48)
}

#[test]
#[ignore = "Leech Seed uses the wrong HP amount. See docs/regressions.md."]
fn opponent_the_replacement_cannot_use_the_previous_big_root() -> Result<()> {
    recipient(Opponent, BIG_ROOT, NO_ITEM, 44)
}
both_sides!(
    magic_guard_stops_loss_after_seed,
    barrier(mon(ABRA, [SPLASH]).ability(MAGIC_GUARD), SPLASH, true)
);
both_sides!(
    protect_blocks_seed,
    barrier(mon(ABRA, [PROTECT]), PROTECT, false)
);
both_sides!(
    substitute_blocks_seed,
    barrier(mon(ABRA, [SUBSTITUTE]), SUBSTITUTE, false)
);
both_sides!(
    grass_blocks_seed,
    barrier(mon(VENUSAUR, [SPLASH]), SPLASH, false)
);
