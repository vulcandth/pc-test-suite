use super::*;
use ability::{
    DAMP, HYPER_CUTTER, MAGIC_GUARD, MOLD_BREAKER, NEUTRALIZING_GAS, ROCK_HEAD, STURDY, SWIFT_SWIM,
};
use item::{FOCUS_BAND, FOCUS_SASH, NO_ITEM};

fn used(
    side: Side,
    user: Mon,
    target: Mon,
    reply: Move,
    allowed: bool,
    damage: bool,
) -> Result<()> {
    let mut b = battle(side, user, target)?;
    b.optional_roll_in(24, 23);
    if b.state().active(side).item == FOCUS_BAND {
        b.accuracy_roll(side, 0).optional_roll_in(100, 0);
    }
    let t = play(&mut b, side, EXPLOSION, reply)?;
    let after = t.after.active(side);
    let other = t.after.active(side.other());
    assert_eq!(after.hp, if allowed { 0 } else { after.max_hp });
    assert_eq!(other.hp < other.max_hp, damage);
    assert_eq!(t.hits.len(), usize::from(damage));
    assert_eq!(after.item, t.before.active(side).item);
    if t.before.active(side).ability == NEUTRALIZING_GAS {
        assert_eq!(after.ability, ability::NO_ABILITY);
    }
    Ok(())
}

fn ability(side: Side, source: Ability, target: Ability, allowed: bool) -> Result<()> {
    let species = match source {
        HYPER_CUTTER | MOLD_BREAKER => PINSIR,
        NEUTRALIZING_GAS => KOFFING,
        _ => GOLDUCK,
    };
    let user = mon(species, [EXPLOSION]).level(20).ability(source);
    let other = mon(GOLDUCK, [SPLASH]).ability(target);
    used(side, user, other, SPLASH, allowed, allowed)
}

fn survival(side: Side, ability: Ability, item: Item) -> Result<()> {
    let species = if ability == MAGIC_GUARD {
        CLEFAIRY
    } else {
        GEODUDE
    };
    let user = mon(species, [EXPLOSION])
        .level(20)
        .ability(ability)
        .item(item);
    used(side, user, mon(MEW, [SPLASH]), SPLASH, true, true)
}

fn guard(side: Side, target: Species, reply: Move, hit: bool) -> Result<()> {
    let user = mon(GEODUDE, [EXPLOSION]).level(20);
    used(side, user, mon(target, [reply]), reply, true, hit)
}

fn accuracy(side: Side, roll: u8, hit: bool) -> Result<()> {
    let user = mon(GEODUDE, [EXPLOSION]).level(20);
    let mut b = builder(side, user, mon(MEW, [SPLASH]))
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll);
    let t = play(&mut b, side, EXPLOSION, SPLASH)?;
    assert!(t.after.active(side).fainted());
    assert_eq!(t.hits.len(), usize::from(hit));
    Ok(())
}

fn substitute(side: Side, level: u8, broken: bool) -> Result<()> {
    let user = mon(GEODUDE, [EXPLOSION, SPLASH]).level(level);
    let mut b = battle(side, user, mon(MEW, [SUBSTITUTE, SPLASH]))?;
    let before = play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let hp = before.after.active(side.other()).hp;
    let t = strike(&mut b, side, EXPLOSION, SPLASH)?;
    let target = t.after.active(side.other());
    assert!(t.after.active(side).fainted());
    assert_eq!(target.hp, hp);
    assert!(t.hits[0].substitute_damage() > 0);
    assert_eq!(target.behind_substitute(), !broken);
    Ok(())
}

fn paralysis(side: Side, roll: u8, moves: bool) -> Result<()> {
    let user = mon(GEODUDE, [EXPLOSION])
        .level(20)
        .status(Status::Paralysis);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    b.rolls([roll]);
    let t = play(&mut b, side, EXPLOSION, SPLASH)?;
    assert_eq!(t.messages.contains("used Explosion!"), moves);
    assert_eq!(t.after.active(side).fainted(), moves);
    assert_eq!(t.hits.len(), usize::from(moves));
    Ok(())
}

#[test]
#[ignore = "Explosion ignores Damp on its user. See docs/regressions.md."]
fn player_damp_blocks_the_holders_own_explosion() -> Result<()> {
    ability(Player, DAMP, SWIFT_SWIM, false)
}

#[test]
fn player_damp_blocks_the_opponents_explosion() -> Result<()> {
    ability(Player, SWIFT_SWIM, DAMP, false)
}

#[test]
fn player_two_damp_users_block_explosion() -> Result<()> {
    ability(Player, DAMP, DAMP, false)
}

#[test]
fn player_swift_swim_on_both_sides_permits_explosion() -> Result<()> {
    ability(Player, SWIFT_SWIM, SWIFT_SWIM, true)
}

#[test]
fn player_mold_breaker_bypasses_damp() -> Result<()> {
    ability(Player, MOLD_BREAKER, DAMP, true)
}

#[test]
fn player_hyper_cutter_respects_damp() -> Result<()> {
    ability(Player, HYPER_CUTTER, DAMP, false)
}

#[test]
fn player_neutralizing_gas_suppresses_damp() -> Result<()> {
    ability(Player, NEUTRALIZING_GAS, DAMP, true)
}

#[test]
#[ignore = "Explosion ignores Damp on its user. See docs/regressions.md."]
fn opponent_damp_blocks_the_holders_own_explosion() -> Result<()> {
    ability(Opponent, DAMP, SWIFT_SWIM, false)
}

#[test]
fn opponent_damp_blocks_the_opponents_explosion() -> Result<()> {
    ability(Opponent, SWIFT_SWIM, DAMP, false)
}

#[test]
fn opponent_two_damp_users_block_explosion() -> Result<()> {
    ability(Opponent, DAMP, DAMP, false)
}

#[test]
fn opponent_swift_swim_on_both_sides_permits_explosion() -> Result<()> {
    ability(Opponent, SWIFT_SWIM, SWIFT_SWIM, true)
}

#[test]
fn opponent_mold_breaker_bypasses_damp() -> Result<()> {
    ability(Opponent, MOLD_BREAKER, DAMP, true)
}

#[test]
fn opponent_hyper_cutter_respects_damp() -> Result<()> {
    ability(Opponent, HYPER_CUTTER, DAMP, false)
}

#[test]
fn opponent_neutralizing_gas_suppresses_damp() -> Result<()> {
    ability(Opponent, NEUTRALIZING_GAS, DAMP, true)
}
both_sides!(sturdy_cannot_save_the_user, survival(STURDY, NO_ITEM));
both_sides!(rock_head_cannot_save_the_user, survival(ROCK_HEAD, NO_ITEM));
both_sides!(
    magic_guard_cannot_save_the_user,
    survival(MAGIC_GUARD, NO_ITEM)
);
both_sides!(focus_sash_remains_unused, survival(ROCK_HEAD, FOCUS_SASH));
both_sides!(
    focus_band_cannot_save_the_user,
    survival(ROCK_HEAD, FOCUS_BAND)
);
both_sides!(protect_still_costs_all_hp, guard(MEW, PROTECT, false));
both_sides!(a_ghost_still_costs_all_hp, guard(GASTLY, SPLASH, false));
both_sides!(a_hit_still_costs_all_hp, guard(MEW, SPLASH, true));
both_sides!(a_miss_still_costs_all_hp, accuracy(99, false));
both_sides!(a_hit_after_an_accuracy_drop_costs_all_hp, accuracy(0, true));
both_sides!(a_broken_substitute_still_costs_all_hp, substitute(75, true));
both_sides!(
    an_intact_substitute_still_costs_all_hp,
    substitute(15, false)
);
both_sides!(
    full_paralysis_prevents_self_destruction,
    paralysis(63, false)
);
both_sides!(
    a_successful_paralysis_check_allows_self_destruction,
    paralysis(64, true)
);

// Mew can learn both moves. Golduck can give Damp to Mew.
fn swap(side: Side, received: Ability, allowed: bool) -> Result<()> {
    let user = mon(MEW, [SKILL_SWAP, EXPLOSION]).level(20);
    let target = mon(GOLDUCK, [CALM_MIND]).ability(received);
    let mut b = battle(side, user, target)?;
    let swap = play(&mut b, side, SKILL_SWAP, CALM_MIND)?;
    assert_eq!(swap.after.active(side).ability, received);
    assert_eq!(
        swap.after.active(side.other()).ability,
        ability::SYNCHRONIZE
    );
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = play(&mut b, side, EXPLOSION, CALM_MIND)?;
    let user = t.after.active(side);
    assert_eq!(user.hp, if allowed { 0 } else { user.max_hp });
    assert_eq!(t.hits.len(), usize::from(allowed));
    Ok(())
}

#[test]
#[ignore = "Explosion ignores Damp on its user. See docs/regressions.md."]
fn player_damp_from_skill_swap_blocks_explosion() -> Result<()> {
    swap(Player, DAMP, false)
}

#[test]
fn player_swift_swim_from_skill_swap_allows_explosion() -> Result<()> {
    swap(Player, SWIFT_SWIM, true)
}

#[test]
#[ignore = "Explosion ignores Damp on its user. See docs/regressions.md."]
fn opponent_damp_from_skill_swap_blocks_explosion() -> Result<()> {
    swap(Opponent, DAMP, false)
}

#[test]
fn opponent_swift_swim_from_skill_swap_allows_explosion() -> Result<()> {
    swap(Opponent, SWIFT_SWIM, true)
}
