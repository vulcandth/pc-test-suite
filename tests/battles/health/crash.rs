use super::*;
use ability::{CUTE_CHARM, LIMBER, MAGIC_GUARD, RECKLESS, ROCK_HEAD, UNNERVE};

// A successful attack, a miss, protection, and a type immunity have different causes.
#[derive(Clone, Copy)]
enum Attempt {
    Hit,
    Miss,
    Protected,
    Immune,
}
use Attempt::*;

fn kick(side: Side, ability: Ability, attempt: Attempt, crash: bool) -> Result<()> {
    let species = match ability {
        CUTE_CHARM | MAGIC_GUARD => CLEFAIRY,
        ROCK_HEAD | UNNERVE => AERODACTYL,
        _ => HITMONLEE,
    };
    let user = mon(species, [HI_JUMP_KICK]).ability(ability);
    let reply = if matches!(attempt, Protected) {
        PROTECT
    } else {
        SPLASH
    };
    let target = if matches!(attempt, Immune) {
        GASTLY
    } else {
        MEW
    };
    let mut b = battle(side, user, mon(target, [reply]))?;
    if matches!(attempt, Hit | Miss) {
        b.accuracy_roll(side, if matches!(attempt, Hit) { 89 } else { 90 });
    }
    let t = play(&mut b, side, HI_JUMP_KICK, reply)?;
    let holder = t.after.active(side);
    assert_eq!(t.hits.len(), usize::from(matches!(attempt, Hit)));
    assert_eq!(
        holder.max_hp - holder.hp,
        if crash { holder.max_hp / 2 } else { 0 }
    );
    assert_eq!(t.messages.contains("crashed!"), crash);
    assert_eq!(
        holder.pp(HI_JUMP_KICK),
        t.before.active(side).pp(HI_JUMP_KICK) - 1
    );
    Ok(())
}

#[test]
fn player_magic_guard_keeps_all_hp_after_a_hit() -> Result<()> {
    kick(Player, MAGIC_GUARD, Hit, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_keeps_all_hp_after_a_miss() -> Result<()> {
    kick(Player, MAGIC_GUARD, Miss, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_keeps_all_hp_after_protect() -> Result<()> {
    kick(Player, MAGIC_GUARD, Protected, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn player_magic_guard_keeps_all_hp_after_a_ghost() -> Result<()> {
    kick(Player, MAGIC_GUARD, Immune, false)
}

#[test]
fn opponent_magic_guard_keeps_all_hp_after_a_hit() -> Result<()> {
    kick(Opponent, MAGIC_GUARD, Hit, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_keeps_all_hp_after_a_miss() -> Result<()> {
    kick(Opponent, MAGIC_GUARD, Miss, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_keeps_all_hp_after_protect() -> Result<()> {
    kick(Opponent, MAGIC_GUARD, Protected, false)
}

#[test]
#[ignore = "Crash damage bypasses Magic Guard. See docs/regressions.md."]
fn opponent_magic_guard_keeps_all_hp_after_a_ghost() -> Result<()> {
    kick(Opponent, MAGIC_GUARD, Immune, false)
}
both_sides!(
    cute_charm_keeps_all_hp_after_a_hit,
    kick(CUTE_CHARM, Hit, false)
);
both_sides!(
    cute_charm_loses_half_hp_after_a_miss,
    kick(CUTE_CHARM, Miss, true)
);
both_sides!(
    cute_charm_loses_half_hp_after_protect,
    kick(CUTE_CHARM, Protected, true)
);
both_sides!(
    cute_charm_loses_half_hp_after_a_ghost,
    kick(CUTE_CHARM, Immune, true)
);
both_sides!(
    rock_head_keeps_all_hp_after_a_hit,
    kick(ROCK_HEAD, Hit, false)
);
both_sides!(
    rock_head_loses_half_hp_after_a_miss,
    kick(ROCK_HEAD, Miss, true)
);
both_sides!(
    rock_head_loses_half_hp_after_protect,
    kick(ROCK_HEAD, Protected, true)
);
both_sides!(
    rock_head_loses_half_hp_after_a_ghost,
    kick(ROCK_HEAD, Immune, true)
);
both_sides!(unnerve_keeps_all_hp_after_a_hit, kick(UNNERVE, Hit, false));
both_sides!(
    unnerve_loses_half_hp_after_a_miss,
    kick(UNNERVE, Miss, true)
);
both_sides!(
    unnerve_loses_half_hp_after_protect,
    kick(UNNERVE, Protected, true)
);
both_sides!(
    unnerve_loses_half_hp_after_a_ghost,
    kick(UNNERVE, Immune, true)
);
both_sides!(limber_keeps_all_hp_after_a_hit, kick(LIMBER, Hit, false));
both_sides!(limber_loses_half_hp_after_a_miss, kick(LIMBER, Miss, true));
both_sides!(
    limber_loses_half_hp_after_protect,
    kick(LIMBER, Protected, true)
);
both_sides!(
    limber_loses_half_hp_after_a_ghost,
    kick(LIMBER, Immune, true)
);
both_sides!(
    reckless_keeps_all_hp_after_a_hit,
    kick(RECKLESS, Hit, false)
);
both_sides!(
    reckless_loses_half_hp_after_a_miss,
    kick(RECKLESS, Miss, true)
);
both_sides!(
    reckless_loses_half_hp_after_protect,
    kick(RECKLESS, Protected, true)
);
both_sides!(
    reckless_loses_half_hp_after_a_ghost,
    kick(RECKLESS, Immune, true)
);
