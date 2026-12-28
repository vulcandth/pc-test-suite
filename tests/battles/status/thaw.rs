use super::*;
use Status::{Freeze, Healthy};
use ability::{HYPER_CUTTER, SHEER_FORCE};

fn target(side: Side, movement: Move, ability: Ability, expected: Status) -> Result<()> {
    let frozen = mon(MEW, [SPLASH]).status(Freeze);
    let other = mon(KRABBY, [movement]).level(30).ability(ability);
    let mut b = battle(side, frozen, other)?;
    b.roll_in(5, 1).accuracy_roll(side.other(), 0);
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).status, Freeze);
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).status, expected);
    assert_eq!(t.messages.contains("was defrosted!"), expected == Healthy);
    Ok(())
}

fn user(side: Side, movement: Move, response: Move, expected: Status) -> Result<()> {
    let frozen = mon(MACHOP, [movement])
        .status(Freeze)
        .ability(ability::NO_GUARD);
    let mut b = battle(side, frozen, mon(SNORLAX, [response]))?;
    if expected == Freeze {
        b.roll_in(5, 1);
    }
    let t = play(&mut b, side, movement, response)?;
    let after = t.after.active(side);
    assert_eq!(after.status, expected);
    assert_eq!(
        t.before.active(side).pp(movement) - after.pp(movement),
        u8::from(expected == Healthy)
    );
    assert_eq!(
        !t.hits.is_empty(),
        expected == Healthy && response == SPLASH
    );
    Ok(())
}

fn misses(side: Side, movement: Move, value: u8, hit: bool) -> Result<()> {
    let frozen = mon(MEW, [movement]).status(Freeze);
    let mut b = builder(side, frozen, mon(SNORLAX, [SPLASH]))
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, value);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side).status, Healthy);
    assert_eq!(!t.hits.is_empty(), hit);
    Ok(())
}

both_sides!(
    hyper_cutter_fire_punch_thaws_the_target,
    target(FIRE_PUNCH, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_fire_punch_thaws_the_target,
    target(FIRE_PUNCH, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_flare_blitz_thaws_the_target,
    target(FLARE_BLITZ, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_flare_blitz_thaws_the_target,
    target(FLARE_BLITZ, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_ember_thaws_the_target,
    target(EMBER, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_ember_thaws_the_target,
    target(EMBER, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_flamethrower_thaws_the_target,
    target(FLAMETHROWER, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_flamethrower_thaws_the_target,
    target(FLAMETHROWER, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_fire_spin_thaws_the_target,
    target(FIRE_SPIN, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_fire_spin_thaws_the_target,
    target(FIRE_SPIN, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_scald_thaws_the_target,
    target(SCALD, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_scald_keeps_the_target_frozen,
    target(SCALD, SHEER_FORCE, Freeze)
);
both_sides!(
    hyper_cutter_fire_blast_thaws_the_target,
    target(FIRE_BLAST, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_fire_blast_thaws_the_target,
    target(FIRE_BLAST, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_flame_charge_thaws_the_target,
    target(FLAME_CHARGE, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_flame_charge_thaws_the_target,
    target(FLAME_CHARGE, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_sacred_fire_thaws_the_target,
    target(SACRED_FIRE, HYPER_CUTTER, Healthy)
);
both_sides!(
    sheer_force_sacred_fire_thaws_the_target,
    target(SACRED_FIRE, SHEER_FORCE, Healthy)
);
both_sides!(
    hyper_cutter_water_gun_keeps_the_target_frozen,
    target(WATER_GUN, HYPER_CUTTER, Freeze)
);
both_sides!(
    sheer_force_water_gun_keeps_the_target_frozen,
    target(WATER_GUN, SHEER_FORCE, Freeze)
);
both_sides!(
    hyper_cutter_tackle_keeps_the_target_frozen,
    target(TACKLE, HYPER_CUTTER, Freeze)
);
both_sides!(
    sheer_force_tackle_keeps_the_target_frozen,
    target(TACKLE, SHEER_FORCE, Freeze)
);
both_sides!(
    flare_blitz_thaws_the_user_against_protect,
    user(FLARE_BLITZ, PROTECT, Healthy)
);
both_sides!(
    flare_blitz_thaws_the_user_against_splash,
    user(FLARE_BLITZ, SPLASH, Healthy)
);
both_sides!(
    scald_thaws_the_user_against_protect,
    user(SCALD, PROTECT, Healthy)
);
both_sides!(
    scald_thaws_the_user_against_splash,
    user(SCALD, SPLASH, Healthy)
);
both_sides!(
    sacred_fire_thaws_the_user_against_protect,
    user(SACRED_FIRE, PROTECT, Healthy)
);
both_sides!(
    sacred_fire_thaws_the_user_against_splash,
    user(SACRED_FIRE, SPLASH, Healthy)
);
both_sides!(
    ember_leaves_the_user_frozen_against_protect,
    user(EMBER, PROTECT, Freeze)
);
both_sides!(
    ember_leaves_the_user_frozen_against_splash,
    user(EMBER, SPLASH, Freeze)
);
both_sides!(
    fire_punch_leaves_the_user_frozen_against_protect,
    user(FIRE_PUNCH, PROTECT, Freeze)
);
both_sides!(
    fire_punch_leaves_the_user_frozen_against_splash,
    user(FIRE_PUNCH, SPLASH, Freeze)
);
both_sides!(
    water_gun_leaves_the_user_frozen_against_protect,
    user(WATER_GUN, PROTECT, Freeze)
);
both_sides!(
    water_gun_leaves_the_user_frozen_against_splash,
    user(WATER_GUN, SPLASH, Freeze)
);
both_sides!(
    flare_blitz_thaws_the_user_on_a_hit,
    misses(FLARE_BLITZ, 0, true)
);
both_sides!(
    flare_blitz_thaws_the_user_on_a_miss,
    misses(FLARE_BLITZ, 99, false)
);
both_sides!(scald_thaws_the_user_on_a_hit, misses(SCALD, 0, true));
both_sides!(scald_thaws_the_user_on_a_miss, misses(SCALD, 99, false));
both_sides!(
    sacred_fire_thaws_the_user_on_a_hit,
    misses(SACRED_FIRE, 0, true)
);
both_sides!(
    sacred_fire_thaws_the_user_on_a_miss,
    misses(SACRED_FIRE, 99, false)
);
