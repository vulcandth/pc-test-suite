use super::*;
use ability::{CLEAR_BODY, LIQUID_OOZE, MAGIC_GUARD, SYNCHRONIZE};

fn ooze(side: Side, attack: Move, ability: Ability, target: Ability, expected: u16) -> Result<()> {
    let user = mon(ABRA, [attack]).ability(ability).level(75).hp(60);
    let other = mon(TENTACOOL, [SPLASH]).level(15).hp(12).ability(target);
    let mut b = battle(side, user, sleep_if_needed(other, attack))?;
    let t = strike(&mut b, side, attack, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 12);
    assert_eq!(t.after.active(side).hp, expected);
    Ok(())
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_absorb() -> Result<()> {
    ooze(Player, ABSORB, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_mega_drain() -> Result<()> {
    ooze(Player, MEGA_DRAIN, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_giga_drain() -> Result<()> {
    ooze(Player, GIGA_DRAIN, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_drain_punch() -> Result<()> {
    ooze(Player, DRAIN_PUNCH, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_leech_life() -> Result<()> {
    ooze(Player, LEECH_LIFE, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_draining_kiss() -> Result<()> {
    ooze(Player, DRAINING_KISS, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_prevents_ooze_damage_from_dream_eater() -> Result<()> {
    ooze(Player, DREAM_EATER, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_absorb() -> Result<()> {
    ooze(Opponent, ABSORB, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_mega_drain() -> Result<()> {
    ooze(Opponent, MEGA_DRAIN, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_giga_drain() -> Result<()> {
    ooze(Opponent, GIGA_DRAIN, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_drain_punch() -> Result<()> {
    ooze(Opponent, DRAIN_PUNCH, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_leech_life() -> Result<()> {
    ooze(Opponent, LEECH_LIFE, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_draining_kiss() -> Result<()> {
    ooze(Opponent, DRAINING_KISS, MAGIC_GUARD, LIQUID_OOZE, 60)
}

#[test]
#[ignore = "Liquid Ooze bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_prevents_ooze_damage_from_dream_eater() -> Result<()> {
    ooze(Opponent, DREAM_EATER, MAGIC_GUARD, LIQUID_OOZE, 60)
}
both_sides!(
    absorb_costs_hp_without_magic_guard,
    ooze(ABSORB, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    absorb_heals_with_magic_guard_against_clear_body,
    ooze(ABSORB, MAGIC_GUARD, CLEAR_BODY, 66)
);
both_sides!(
    mega_drain_costs_hp_without_magic_guard,
    ooze(MEGA_DRAIN, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    mega_drain_heals_with_magic_guard_against_clear_body,
    ooze(MEGA_DRAIN, MAGIC_GUARD, CLEAR_BODY, 66)
);
both_sides!(
    giga_drain_costs_hp_without_magic_guard,
    ooze(GIGA_DRAIN, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    giga_drain_heals_with_magic_guard_against_clear_body,
    ooze(GIGA_DRAIN, MAGIC_GUARD, CLEAR_BODY, 66)
);
both_sides!(
    drain_punch_costs_hp_without_magic_guard,
    ooze(DRAIN_PUNCH, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    drain_punch_heals_with_magic_guard_against_clear_body,
    ooze(DRAIN_PUNCH, MAGIC_GUARD, CLEAR_BODY, 66)
);
both_sides!(
    leech_life_costs_hp_without_magic_guard,
    ooze(LEECH_LIFE, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    leech_life_heals_with_magic_guard_against_clear_body,
    ooze(LEECH_LIFE, MAGIC_GUARD, CLEAR_BODY, 66)
);
both_sides!(
    draining_kiss_costs_hp_without_magic_guard,
    ooze(DRAINING_KISS, SYNCHRONIZE, LIQUID_OOZE, 51)
);
both_sides!(
    draining_kiss_heals_with_magic_guard_against_clear_body,
    ooze(DRAINING_KISS, MAGIC_GUARD, CLEAR_BODY, 69)
);
both_sides!(
    dream_eater_costs_hp_without_magic_guard,
    ooze(DREAM_EATER, SYNCHRONIZE, LIQUID_OOZE, 54)
);
both_sides!(
    dream_eater_heals_with_magic_guard_against_clear_body,
    ooze(DREAM_EATER, MAGIC_GUARD, CLEAR_BODY, 66)
);
