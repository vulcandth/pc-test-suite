use super::physical;
use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

// Express the type multiplier in half units. A neutral hit has two units.
fn damage(b: &mut Battle, side: Side, power: u32, halves: u32) -> Result<()> {
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(b, side, LOW_KICK, SPLASH)?;
    let hit = t.hits_by(side).next().expect("Low Kick hit");
    assert!(!hit.critical);
    let expected = physical(&t, side, power) * halves / 2;
    assert!(expected < u32::from(hit.hp_before));
    assert_eq!(u32::from(hit.damage()), expected);
    Ok(())
}

fn weight(side: Side, target: Mon, power: u32, halves: u32) -> Result<()> {
    let user = mon(RAICHU, [LOW_KICK]).ability(ability::NO_GUARD);
    let mut b = battle(side, user, target.level(80))?;
    damage(&mut b, side, power, halves)
}

fn metal(side: Side, attacker: Ability, target: Ability, power: u32) -> Result<()> {
    let user = mon(PINSIR, [LOW_KICK]).ability(attacker);
    let foe = mon(SCIZOR, [SPLASH]).ability(target);
    let mut b = battle(side, user, foe)?;
    damage(&mut b, side, power, 2)
}

fn copied(side: Side, response: Move, power: u32, halves: u32) -> Result<()> {
    let user = mon(RAPIDASH, [LOW_KICK, SPLASH]).ability(ability::RUN_AWAY);
    let target = mon(MEW, [TRANSFORM, SPLASH]);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, SPLASH, response)?;
    assert_eq!(
        t.after.active(side.other()).transformed(),
        response == TRANSFORM
    );
    damage(&mut b, side, power, halves)
}

both_sides!(
    vulpix_at_9_9_kg_gives_power_20,
    weight(mon(VULPIX, [SPLASH]), 20, 2)
);

both_sides!(
    magikarp_at_10_kg_gives_power_40,
    weight(mon(MAGIKARP, [SPLASH]), 40, 2)
);

both_sides!(
    jolteon_at_24_5_kg_gives_power_40,
    weight(mon(JOLTEON, [SPLASH]), 40, 2)
);

both_sides!(
    flareon_at_25_kg_gives_power_60,
    weight(mon(FLAREON, [SPLASH]), 60, 2)
);

both_sides!(
    hitmonlee_at_49_8_kg_gives_power_60,
    weight(mon(HITMONLEE, [SPLASH]), 60, 2)
);

both_sides!(
    hitmonchan_at_50_2_kg_gives_power_80,
    weight(mon(HITMONCHAN, [SPLASH]), 80, 2)
);

both_sides!(
    rapidash_at_95_kg_gives_power_80,
    weight(mon(RAPIDASH, [SPLASH]), 80, 2)
);

both_sides!(
    venusaur_at_100_kg_gives_power_100,
    weight(mon(VENUSAUR, [SPLASH]), 100, 1)
);

both_sides!(
    entei_at_198_kg_gives_power_100,
    weight(mon(ENTEI, [SPLASH]), 100, 2)
);

both_sides!(
    tyranitar_at_202_kg_gives_power_120,
    weight(mon(TYRANITAR, [SPLASH]).ability(ability::UNNERVE), 120, 8)
);

both_sides!(
    raticate_at_18_5_kg_gives_power_40,
    weight(mon(RATICATE, [SPLASH]), 40, 4)
);

both_sides!(
    raticate_alolan_at_25_5_kg_gives_power_60,
    weight(mon(RATICATE, [SPLASH]).form(form::ALOLAN), 60, 8)
);

both_sides!(
    exeggutor_at_120_kg_gives_power_100,
    weight(mon(EXEGGUTOR, [SPLASH]), 100, 1)
);

both_sides!(
    exeggutor_alolan_at_415_6_kg_gives_power_120,
    weight(mon(EXEGGUTOR, [SPLASH]).form(form::ALOLAN), 120, 2)
);

both_sides!(
    ponyta_at_30_kg_gives_power_60,
    weight(mon(PONYTA, [SPLASH]), 60, 2)
);

both_sides!(
    ponyta_galarian_at_24_kg_gives_power_40,
    weight(mon(PONYTA, [SPLASH]).form(form::GALARIAN), 40, 1)
);

both_sides!(
    sandshrew_at_12_kg_gives_power_40,
    weight(mon(SANDSHREW, [SPLASH]), 40, 2)
);

both_sides!(
    sandshrew_alolan_at_40_kg_gives_power_60,
    weight(mon(SANDSHREW, [SPLASH]).form(form::ALOLAN), 60, 8)
);

both_sides!(
    scizor_has_full_weight_with_swarm,
    metal(ability::HYPER_CUTTER, ability::SWARM, 100)
);

both_sides!(
    light_metal_halves_the_weight_of_scizor,
    metal(ability::HYPER_CUTTER, ability::LIGHT_METAL, 80)
);

both_sides!(
    mold_breaker_ignores_light_metal,
    metal(ability::MOLD_BREAKER, ability::LIGHT_METAL, 100)
);

both_sides!(
    mold_breaker_keeps_the_weight_with_swarm,
    metal(ability::MOLD_BREAKER, ability::SWARM, 100)
);

both_sides!(uses_the_weight_after_transform, copied(TRANSFORM, 80, 2));

both_sides!(keeps_the_weight_without_transform, copied(SPLASH, 20, 1));
