use super::*;
use ability::{CLEAR_BODY, LIQUID_OOZE};

// A level 15 user leaves the substitute in place. A level 100 user breaks it.
fn hit(side: Side, attack: Move, ability: Ability, breaks: bool) -> Result<(Battle, u16)> {
    let user = mon(MEW, [SPLASH, attack])
        .hp(24)
        .level(if breaks { 100 } else { 15 });
    let target = mon(TENTACOOL, [SUBSTITUTE, REST, SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    if attack == DREAM_EATER {
        let setup = play(&mut b, side, SPLASH, REST)?;
        assert_eq!(setup.after.active(side.other()).status, Status::Sleep(3));
    }
    let t = strike(&mut b, side, attack, SPLASH)?;
    let hit = t.hits[0];
    assert!(hit.hit_substitute);
    assert_eq!(hit.substitute_before, 28);
    assert_eq!(hit.substitute_after == 0, breaks);
    assert_eq!(hit.damage(), 0);
    let loss = hit.substitute_damage();
    assert!(loss > 0);
    assert_eq!(t.after.active(side.other()).hp, hit.hp_before);
    Ok((b, loss))
}

fn leech(side: Side, attack: Move, ability: Ability, breaks: bool) -> Result<()> {
    let (b, damage) = hit(side, attack, ability, breaks)?;
    let drain = if attack == DRAINING_KISS {
        damage * 3 / 4
    } else {
        damage / 2
    };
    let amount = drain.max(1);
    let expected = if ability == LIQUID_OOZE {
        24 - amount
    } else {
        24 + amount
    };
    assert_eq!(b.state().active(side).hp, expected);
    Ok(())
}

fn recoil(side: Side, attack: Move, divisor: u16, breaks: bool) -> Result<()> {
    let (b, damage) = hit(side, attack, CLEAR_BODY, breaks)?;
    let cost = (damage / divisor).max(1);
    assert_eq!(24 - b.state().active(side).hp, cost);
    Ok(())
}

#[test]
fn player_dream_eater_heals_on_a_break() -> Result<()> {
    leech(Player, DREAM_EATER, CLEAR_BODY, true)
}

#[test]
fn player_dream_eater_costs_hp_with_ooze_on_a_break() -> Result<()> {
    leech(Player, DREAM_EATER, LIQUID_OOZE, true)
}

#[test]
fn player_dream_eater_heals_on_a_partial_hit() -> Result<()> {
    leech(Player, DREAM_EATER, CLEAR_BODY, false)
}

#[test]
fn player_dream_eater_costs_hp_with_ooze_on_a_partial_hit() -> Result<()> {
    leech(Player, DREAM_EATER, LIQUID_OOZE, false)
}

#[test]
#[ignore = "The move uses one quarter for recoil when the substitute breaks. See docs/regressions.md."]
fn player_brave_bird_recoil_on_a_break() -> Result<()> {
    recoil(Player, BRAVE_BIRD, 3, true)
}

#[test]
fn player_brave_bird_recoil_on_a_partial_hit() -> Result<()> {
    recoil(Player, BRAVE_BIRD, 3, false)
}

#[test]
fn opponent_dream_eater_heals_on_a_break() -> Result<()> {
    leech(Opponent, DREAM_EATER, CLEAR_BODY, true)
}

#[test]
fn opponent_dream_eater_costs_hp_with_ooze_on_a_break() -> Result<()> {
    leech(Opponent, DREAM_EATER, LIQUID_OOZE, true)
}

#[test]
fn opponent_dream_eater_heals_on_a_partial_hit() -> Result<()> {
    leech(Opponent, DREAM_EATER, CLEAR_BODY, false)
}

#[test]
fn opponent_dream_eater_costs_hp_with_ooze_on_a_partial_hit() -> Result<()> {
    leech(Opponent, DREAM_EATER, LIQUID_OOZE, false)
}

#[test]
#[ignore = "The move uses one quarter for recoil when the substitute breaks. See docs/regressions.md."]
fn opponent_brave_bird_recoil_on_a_break() -> Result<()> {
    recoil(Opponent, BRAVE_BIRD, 3, true)
}

#[test]
fn opponent_brave_bird_recoil_on_a_partial_hit() -> Result<()> {
    recoil(Opponent, BRAVE_BIRD, 3, false)
}
both_sides!(absorb_heals_on_a_break, leech(ABSORB, CLEAR_BODY, true));
both_sides!(
    absorb_costs_hp_with_ooze_on_a_break,
    leech(ABSORB, LIQUID_OOZE, true)
);
both_sides!(
    absorb_heals_on_a_partial_hit,
    leech(ABSORB, CLEAR_BODY, false)
);
both_sides!(
    absorb_costs_hp_with_ooze_on_a_partial_hit,
    leech(ABSORB, LIQUID_OOZE, false)
);
both_sides!(
    mega_drain_heals_on_a_break,
    leech(MEGA_DRAIN, CLEAR_BODY, true)
);
both_sides!(
    mega_drain_costs_hp_with_ooze_on_a_break,
    leech(MEGA_DRAIN, LIQUID_OOZE, true)
);
both_sides!(
    mega_drain_heals_on_a_partial_hit,
    leech(MEGA_DRAIN, CLEAR_BODY, false)
);
both_sides!(
    mega_drain_costs_hp_with_ooze_on_a_partial_hit,
    leech(MEGA_DRAIN, LIQUID_OOZE, false)
);
both_sides!(
    giga_drain_heals_on_a_break,
    leech(GIGA_DRAIN, CLEAR_BODY, true)
);
both_sides!(
    giga_drain_costs_hp_with_ooze_on_a_break,
    leech(GIGA_DRAIN, LIQUID_OOZE, true)
);
both_sides!(
    giga_drain_heals_on_a_partial_hit,
    leech(GIGA_DRAIN, CLEAR_BODY, false)
);
both_sides!(
    giga_drain_costs_hp_with_ooze_on_a_partial_hit,
    leech(GIGA_DRAIN, LIQUID_OOZE, false)
);
both_sides!(
    drain_punch_heals_on_a_break,
    leech(DRAIN_PUNCH, CLEAR_BODY, true)
);
both_sides!(
    drain_punch_costs_hp_with_ooze_on_a_break,
    leech(DRAIN_PUNCH, LIQUID_OOZE, true)
);
both_sides!(
    drain_punch_heals_on_a_partial_hit,
    leech(DRAIN_PUNCH, CLEAR_BODY, false)
);
both_sides!(
    drain_punch_costs_hp_with_ooze_on_a_partial_hit,
    leech(DRAIN_PUNCH, LIQUID_OOZE, false)
);
both_sides!(
    leech_life_heals_on_a_break,
    leech(LEECH_LIFE, CLEAR_BODY, true)
);
both_sides!(
    leech_life_costs_hp_with_ooze_on_a_break,
    leech(LEECH_LIFE, LIQUID_OOZE, true)
);
both_sides!(
    leech_life_heals_on_a_partial_hit,
    leech(LEECH_LIFE, CLEAR_BODY, false)
);
both_sides!(
    leech_life_costs_hp_with_ooze_on_a_partial_hit,
    leech(LEECH_LIFE, LIQUID_OOZE, false)
);
both_sides!(
    draining_kiss_heals_on_a_break,
    leech(DRAINING_KISS, CLEAR_BODY, true)
);
both_sides!(
    draining_kiss_costs_hp_with_ooze_on_a_break,
    leech(DRAINING_KISS, LIQUID_OOZE, true)
);
both_sides!(
    draining_kiss_heals_on_a_partial_hit,
    leech(DRAINING_KISS, CLEAR_BODY, false)
);
both_sides!(
    draining_kiss_costs_hp_with_ooze_on_a_partial_hit,
    leech(DRAINING_KISS, LIQUID_OOZE, false)
);
both_sides!(take_down_recoil_on_a_break, recoil(TAKE_DOWN, 4, true));
both_sides!(
    take_down_recoil_on_a_partial_hit,
    recoil(TAKE_DOWN, 4, false)
);
both_sides!(wild_charge_recoil_on_a_break, recoil(WILD_CHARGE, 4, true));
both_sides!(
    wild_charge_recoil_on_a_partial_hit,
    recoil(WILD_CHARGE, 4, false)
);
both_sides!(
    double_edge_recoil_on_a_break,
    recoil(DOUBLE_EDGE, 3, true),
    ignore_both =
        "The move uses one quarter for recoil when the substitute breaks. See docs/regressions.md."
);
both_sides!(
    double_edge_recoil_on_a_partial_hit,
    recoil(DOUBLE_EDGE, 3, false)
);
both_sides!(
    flare_blitz_recoil_on_a_break,
    recoil(FLARE_BLITZ, 3, true),
    ignore_both =
        "The move uses one quarter for recoil when the substitute breaks. See docs/regressions.md."
);
both_sides!(
    flare_blitz_recoil_on_a_partial_hit,
    recoil(FLARE_BLITZ, 3, false)
);
