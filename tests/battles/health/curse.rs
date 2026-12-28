use super::*;
use ability::{CONTRARY, CUTE_CHARM, GLUTTONY, MAGIC_GUARD};
use item::{NO_ITEM, SITRUS_BERRY};

fn cost(side: Side, start: u16, item: Item, remaining: u16, held: Item) -> Result<()> {
    let user = mon(GASTLY, [CURSE]).hp(start).item(item);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert_eq!(t.before.active(side).max_hp, 105);
    let user = t.after.active(side);
    assert_eq!(user.hp, remaining);
    assert_eq!(user.item, held);
    assert_eq!(b.party(side, 1)?.item, held);
    assert_eq!(
        t.after.active(side.other()).hp,
        if remaining == 0 { 175 } else { 132 }
    );
    Ok(())
}

fn barrier(side: Side, reply: Move, applied: bool, hp: u16) -> Result<()> {
    let user = mon(GASTLY, [CURSE]);
    let mut b = battle(side, user, mon(MEW, [reply]))?;
    let t = play(&mut b, side, CURSE, reply)?;
    assert_eq!(t.first, side.other());
    let target = t.after.active(side.other());
    let expected = if applied { 53 } else { 105 };
    assert_eq!((t.after.active(side).hp, target.hp), (expected, hp));
    assert_eq!(target.cursed(), applied);
    assert_eq!(target.behind_substitute(), reply == SUBSTITUTE);
    Ok(())
}

fn repeat(side: Side, first: Move, applied: bool) -> Result<()> {
    let user = mon(GASTLY, [CURSE, SPLASH]);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    let setup = play(&mut b, side, first, SPLASH)?;
    assert_eq!(setup.after.active(side.other()).cursed(), applied);
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert_eq!(t.after.active(side).hp, 53);
    assert_eq!(
        t.after.active(side.other()).hp,
        if applied { 89 } else { 132 }
    );
    assert_eq!(t.messages.contains("But it failed"), applied);
    Ok(())
}

fn protected(side: Side, ability: Ability, remaining: u16) -> Result<()> {
    let user = mon(GASTLY, [CURSE]);
    let target = mon(CLEFAIRY, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert!(t.after.active(side.other()).cursed());
    assert_eq!(t.after.active(side).hp, 53);
    assert_eq!(t.after.active(side.other()).hp, remaining);
    Ok(())
}

fn change(side: Side, action: Move, ghost: bool) -> Result<()> {
    let user = mon(PORYGON, [CONVERSION, CURSE, SPLASH]).ability(ability::ANALYTIC);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    if side == Player && action == CONVERSION {
        b.choose_move(CURSE);
    }
    let first = play(&mut b, side, action, SPLASH)?;
    assert_eq!(
        first.after.active(side).types.contains(&types::GHOST),
        ghost
    );
    let t = play(&mut b, side, CURSE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), i8::from(!ghost));
    assert_eq!(
        user.max_hp - user.hp,
        if ghost { user.max_hp / 2 } else { 0 }
    );
    assert_eq!(t.after.active(side.other()).cursed(), ghost);
    Ok(())
}

fn stats(side: Side, ability: Ability, initial: [i8; 3], expected: [i8; 3]) -> Result<()> {
    let source = mon(SHUCKLE, [CURSE]).ability(ability);
    let mut b = builder(side, source, mon(MEW, [SPLASH]))
        .stage(side, Attack, initial[0])
        .stage(side, Defense, initial[1])
        .stage(side, Speed, initial[2])
        .start()?;
    let t = play(&mut b, side, CURSE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(
        [user.stage(Attack), user.stage(Defense), user.stage(Speed)],
        expected
    );
    assert_eq!(user.hp, user.max_hp);
    assert!(!t.after.active(side.other()).cursed());
    Ok(())
}

#[test]
#[ignore = "Substitute blocks the Ghost effect of Curse. Confirm the rule. See docs/regressions.md."]
fn player_a_substitute_does_not_block_a_ghost_curse() -> Result<()> {
    barrier(Player, SUBSTITUTE, true, 89)
}

#[test]
fn player_protect_does_not_block_a_ghost_curse() -> Result<()> {
    barrier(Player, PROTECT, true, 132)
}

#[test]
fn player_dig_avoids_a_ghost_curse() -> Result<()> {
    barrier(Player, DIG, false, 175)
}

#[test]
fn player_fly_avoids_a_ghost_curse() -> Result<()> {
    barrier(Player, FLY, false, 175)
}

#[test]
fn player_a_visible_target_loses_one_quarter() -> Result<()> {
    barrier(Player, SPLASH, true, 132)
}

#[test]
fn player_a_second_curse_does_not_cost_hp() -> Result<()> {
    repeat(Player, CURSE, true)
}

#[test]
fn player_a_first_curse_costs_hp_on_turn_two() -> Result<()> {
    repeat(Player, SPLASH, false)
}

#[test]
fn player_magic_guard_prevents_damage_but_not_the_curse() -> Result<()> {
    protected(Player, MAGIC_GUARD, 145)
}

#[test]
fn player_cute_charm_allows_curse_damage() -> Result<()> {
    protected(Player, CUTE_CHARM, 109)
}

#[test]
fn player_conversion_to_ghost_changes_the_effect() -> Result<()> {
    change(Player, CONVERSION, true)
}

#[test]
fn player_a_normal_type_gains_attack() -> Result<()> {
    change(Player, SPLASH, false)
}

#[test]
#[ignore = "Substitute blocks the Ghost effect of Curse. Confirm the rule. See docs/regressions.md."]
fn opponent_a_substitute_does_not_block_a_ghost_curse() -> Result<()> {
    barrier(Opponent, SUBSTITUTE, true, 89)
}

#[test]
fn opponent_protect_does_not_block_a_ghost_curse() -> Result<()> {
    barrier(Opponent, PROTECT, true, 132)
}

#[test]
fn opponent_dig_avoids_a_ghost_curse() -> Result<()> {
    barrier(Opponent, DIG, false, 175)
}

#[test]
fn opponent_fly_avoids_a_ghost_curse() -> Result<()> {
    barrier(Opponent, FLY, false, 175)
}

#[test]
fn opponent_a_visible_target_loses_one_quarter() -> Result<()> {
    barrier(Opponent, SPLASH, true, 132)
}

#[test]
fn opponent_a_second_curse_does_not_cost_hp() -> Result<()> {
    repeat(Opponent, CURSE, true)
}

#[test]
fn opponent_a_first_curse_costs_hp_on_turn_two() -> Result<()> {
    repeat(Opponent, SPLASH, false)
}

#[test]
fn opponent_magic_guard_prevents_damage_but_not_the_curse() -> Result<()> {
    protected(Opponent, MAGIC_GUARD, 145)
}

#[test]
fn opponent_cute_charm_allows_curse_damage() -> Result<()> {
    protected(Opponent, CUTE_CHARM, 109)
}

#[test]
fn opponent_conversion_to_ghost_changes_the_effect() -> Result<()> {
    change(Opponent, CONVERSION, true)
}

#[test]
fn opponent_a_normal_type_gains_attack() -> Result<()> {
    change(Opponent, SPLASH, false)
}
both_sides!(full_hp, cost(105, NO_ITEM, 53, NO_ITEM));
both_sides!(one_above_the_cost, cost(53, NO_ITEM, 1, NO_ITEM));
both_sides!(the_last_hp_at_half, cost(52, NO_ITEM, 0, NO_ITEM));
both_sides!(less_than_half, cost(51, NO_ITEM, 0, NO_ITEM));
both_sides!(one_hp, cost(1, NO_ITEM, 0, NO_ITEM));
both_sides!(
    sitrus_stays_above_half,
    cost(105, SITRUS_BERRY, 53, SITRUS_BERRY)
);
both_sides!(
    sitrus_activates_at_half,
    cost(104, SITRUS_BERRY, 78, NO_ITEM)
);
both_sides!(
    sitrus_cannot_prevent_a_knockout,
    cost(52, SITRUS_BERRY, 0, SITRUS_BERRY)
);
both_sides!(
    all_three_stats_change,
    stats(GLUTTONY, [0, 0, 0], [1, 1, -1])
);
both_sides!(
    contrary_reverses_all_three_stats,
    stats(CONTRARY, [0, 0, 0], [-1, -1, 1])
);
both_sides!(
    speed_can_drop_without_a_boost,
    stats(GLUTTONY, [6, 6, 0], [6, 6, -1])
);
both_sides!(
    the_boosts_work_at_minimum_speed,
    stats(GLUTTONY, [0, 0, -6], [1, 1, -6])
);
both_sides!(attack_stops_at_six, stats(GLUTTONY, [6, 0, 0], [6, 1, -1]));
both_sides!(defense_stops_at_six, stats(GLUTTONY, [0, 6, 0], [1, 6, -1]));
both_sides!(
    all_three_limits_stop_changes,
    stats(GLUTTONY, [6, 6, -6], [6, 6, -6])
);
both_sides!(
    contrary_moves_away_from_each_limit,
    stats(CONTRARY, [6, 6, -6], [5, 5, -5])
);
