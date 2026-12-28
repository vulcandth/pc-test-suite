use super::*;
use BattleFormat::{Inverse, Standard};
use ability::{EARLY_BIRD, SCRAPPY};

fn check(b: &mut Battle, side: Side, reply: Move, attack: Move, blocked: bool) -> Result<()> {
    let t = play(b, side, reply, attack)?;
    let lost = one_hit(&t, side);
    assert!(lost > 0);
    if blocked {
        immune(&t, side);
    } else {
        answer(&t, side, 2 * lost);
    }
    Ok(())
}

fn matchup(
    side: Side,
    reply: Move,
    attack: Move,
    species: Species,
    format: BattleFormat,
    blocked: bool,
) -> Result<()> {
    // A flinch from Stench would prevent the reply before the type check.
    let attacker = mon(species, [attack]);
    let attacker = if species == GRIMER {
        attacker.ability(ability::STICKY_HOLD)
    } else {
        attacker
    };
    let mut b = builder(side, mon(WOBBUFFET, [reply]), attacker)
        .format(format)
        .start()?;
    check(&mut b, side, reply, attack, blocked)
}

fn scrappy(
    side: Side,
    reply: Move,
    attack: Move,
    species: Species,
    ability: Ability,
    blocked: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(KANGASKHAN, [reply]).ability(ability),
        mon(species, [attack]),
    )?;
    check(&mut b, side, reply, attack, blocked)
}

both_sides!(
    standard_ghost_blocks_counter,
    matchup(COUNTER, SEISMIC_TOSS, GASTLY, Standard, true)
);
both_sides!(
    inverse_ghost_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, GASTLY, Inverse, false)
);
both_sides!(
    standard_normal_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, EEVEE, Standard, false)
);
both_sides!(
    inverse_normal_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, EEVEE, Inverse, false)
);
both_sides!(
    standard_poison_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, GRIMER, Standard, false)
);
both_sides!(
    inverse_poison_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, GRIMER, Inverse, false)
);
both_sides!(
    standard_water_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, SQUIRTLE, Standard, false)
);
both_sides!(
    inverse_water_takes_counter,
    matchup(COUNTER, SEISMIC_TOSS, SQUIRTLE, Inverse, false)
);
both_sides!(
    standard_dark_blocks_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, UMBREON, Standard, true)
);
both_sides!(
    inverse_dark_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, UMBREON, Inverse, false)
);
both_sides!(
    standard_poison_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, GRIMER, Standard, false)
);
both_sides!(
    inverse_poison_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, GRIMER, Inverse, false)
);
both_sides!(
    standard_psychic_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, MEW, Standard, false)
);
both_sides!(
    inverse_psychic_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, MEW, Inverse, false)
);
both_sides!(
    standard_water_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, SQUIRTLE, Standard, false)
);
both_sides!(
    inverse_water_takes_mirror_coat,
    matchup(MIRROR_COAT, DRAGON_RAGE, SQUIRTLE, Inverse, false)
);
both_sides!(
    scrappy_lets_counter_hit_a_ghost,
    scrappy(COUNTER, SEISMIC_TOSS, GASTLY, SCRAPPY, false)
);
both_sides!(
    early_bird_leaves_a_ghost_immune,
    scrappy(COUNTER, SEISMIC_TOSS, GASTLY, EARLY_BIRD, true)
);
both_sides!(
    scrappy_does_not_bypass_dark_immunity,
    scrappy(MIRROR_COAT, DRAGON_RAGE, UMBREON, SCRAPPY, true)
);
both_sides!(
    early_bird_leaves_a_dark_type_immune,
    scrappy(MIRROR_COAT, DRAGON_RAGE, UMBREON, EARLY_BIRD, true)
);
