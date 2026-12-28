use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD, POISON_POINT, ROCK_HEAD, SHEER_FORCE, UNNERVE};
use item::{LIFE_ORB, NO_ITEM, SHELL_BELL};

// The hit removes the last HP of a low-level target. Excess damage does not count.
fn cost(side: Side, movement: Move, item: Item, start: u16, hit: u16, after: u16) -> Result<()> {
    let user = mon(MEW, [movement]).hp(start).item(item);
    let target = mon(SMEARGLE, [SPLASH]).level(10).hp(hit);
    let mut b = battle(side, user, sleep_if_needed(target, movement))?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits[0].damage(), hit);
    let holder = t.after.active(side);
    assert_eq!(holder.max_hp, 175);
    assert_eq!(holder.hp, after);
    assert_eq!(holder.item, item);
    Ok(())
}

fn ability(side: Side, source: Ability, movement: Move, recoil: u16, pays: bool) -> Result<()> {
    let species = match source {
        CUTE_CHARM | MAGIC_GUARD => CLEFAIRY,
        ROCK_HEAD | UNNERVE => AERODACTYL,
        _ => NIDOKING,
    };
    let user = mon(species, [movement]).item(LIFE_ORB).ability(source);
    let other = mon(SMEARGLE, [SPLASH]).level(10).hp(24);
    let mut b = battle(side, user, other)?;
    let t = strike(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 24);
    let holder = t.after.active(side);
    let orb = if pays { holder.max_hp / 10 } else { 0 };
    assert_eq!(holder.max_hp - holder.hp, recoil + orb);
    Ok(())
}

both_sides!(
    shell_bell_uses_the_last_hit_point,
    cost(TACKLE, SHELL_BELL, 60, 1, 61)
);
both_sides!(
    shell_bell_rounds_down_at_fifteen,
    cost(TACKLE, SHELL_BELL, 60, 15, 61)
);
both_sides!(
    shell_bell_recovers_two_at_sixteen,
    cost(TACKLE, SHELL_BELL, 60, 16, 62)
);
both_sides!(
    shell_bell_stops_at_the_hp_limit,
    cost(TACKLE, SHELL_BELL, 174, 24, 175)
);
both_sides!(
    no_item_keeps_hp_after_a_knockout,
    cost(TACKLE, NO_ITEM, 60, 24, 60)
);
both_sides!(
    life_orb_costs_the_same_for_one_hp,
    cost(TACKLE, LIFE_ORB, 60, 1, 43)
);
both_sides!(
    life_orb_costs_the_same_for_twenty_four_hp,
    cost(TACKLE, LIFE_ORB, 60, 24, 43)
);
both_sides!(
    life_orb_can_remove_the_last_hp,
    cost(TACKLE, LIFE_ORB, 17, 24, 0)
);
both_sides!(
    the_user_survives_one_above_the_cost,
    cost(TACKLE, LIFE_ORB, 18, 24, 1)
);
both_sides!(
    shell_bell_cannot_revive_a_fainted_user,
    cost(DOUBLE_EDGE, SHELL_BELL, 8, 24, 0)
);
both_sides!(
    shell_bell_heals_a_survivor_at_one_hp,
    cost(DOUBLE_EDGE, SHELL_BELL, 9, 24, 4)
);
both_sides!(
    shell_bell_heals_recoil_from_full_hp,
    cost(DOUBLE_EDGE, SHELL_BELL, 175, 24, 170)
);
both_sides!(
    life_orb_follows_recovery_at_full_hp,
    cost(GIGA_DRAIN, LIFE_ORB, 175, 24, 158)
);
both_sides!(
    life_orb_follows_recovery_at_one_hp,
    cost(GIGA_DRAIN, LIFE_ORB, 1, 24, 0)
);
both_sides!(
    giga_drain_can_prevent_a_life_orb_knockout,
    cost(GIGA_DRAIN, LIFE_ORB, 6, 24, 1)
);
both_sides!(
    shell_bell_after_take_down,
    cost(TAKE_DOWN, SHELL_BELL, 60, 24, 57)
);
both_sides!(
    life_orb_after_take_down,
    cost(TAKE_DOWN, LIFE_ORB, 60, 24, 37)
);
both_sides!(
    shell_bell_after_wild_charge,
    cost(WILD_CHARGE, SHELL_BELL, 60, 24, 57)
);
both_sides!(
    life_orb_after_wild_charge,
    cost(WILD_CHARGE, LIFE_ORB, 60, 24, 37)
);
both_sides!(
    shell_bell_after_double_edge,
    cost(DOUBLE_EDGE, SHELL_BELL, 60, 24, 55)
);
both_sides!(
    life_orb_after_double_edge,
    cost(DOUBLE_EDGE, LIFE_ORB, 60, 24, 35)
);
both_sides!(
    shell_bell_after_flare_blitz,
    cost(FLARE_BLITZ, SHELL_BELL, 60, 24, 55)
);
both_sides!(
    life_orb_after_flare_blitz,
    cost(FLARE_BLITZ, LIFE_ORB, 60, 24, 35)
);
both_sides!(
    shell_bell_after_drain_punch,
    cost(DRAIN_PUNCH, SHELL_BELL, 60, 24, 75)
);
both_sides!(
    life_orb_after_drain_punch,
    cost(DRAIN_PUNCH, LIFE_ORB, 60, 24, 55)
);
both_sides!(
    shell_bell_after_draining_kiss,
    cost(DRAINING_KISS, SHELL_BELL, 60, 24, 81)
);
both_sides!(
    life_orb_after_draining_kiss,
    cost(DRAINING_KISS, LIFE_ORB, 60, 24, 61)
);
both_sides!(
    shell_bell_after_dream_eater,
    cost(DREAM_EATER, SHELL_BELL, 60, 24, 75)
);
both_sides!(
    life_orb_after_dream_eater,
    cost(DREAM_EATER, LIFE_ORB, 60, 24, 55)
);
both_sides!(
    shell_bell_after_giga_drain,
    cost(GIGA_DRAIN, SHELL_BELL, 60, 24, 75)
);
both_sides!(
    life_orb_after_giga_drain,
    cost(GIGA_DRAIN, LIFE_ORB, 60, 24, 55)
);
both_sides!(
    magic_guard_prevents_both_costs,
    ability(MAGIC_GUARD, DOUBLE_EDGE, 0, false)
);
both_sides!(
    cute_charm_prevents_neither_cost,
    ability(CUTE_CHARM, DOUBLE_EDGE, 8, true)
);
both_sides!(
    rock_head_prevents_only_move_recoil,
    ability(ROCK_HEAD, DOUBLE_EDGE, 0, true)
);
both_sides!(
    unnerve_costs_move_recoil_and_life_orb_hp,
    ability(UNNERVE, DOUBLE_EDGE, 8, true)
);
both_sides!(
    sheer_force_removes_the_orb_cost_for_flare_blitz,
    ability(SHEER_FORCE, FLARE_BLITZ, 8, false)
);
both_sides!(
    poison_point_keeps_the_orb_cost_for_flare_blitz,
    ability(POISON_POINT, FLARE_BLITZ, 8, true)
);
both_sides!(
    sheer_force_keeps_the_orb_cost_for_double_edge,
    ability(SHEER_FORCE, DOUBLE_EDGE, 8, true)
);
both_sides!(
    sheer_force_removes_the_orb_cost_for_ice_beam,
    ability(SHEER_FORCE, ICE_BEAM, 0, false)
);
both_sides!(
    poison_point_keeps_the_orb_cost_for_ice_beam,
    ability(POISON_POINT, ICE_BEAM, 0, true)
);
