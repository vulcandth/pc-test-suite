use super::*;
use Status::{Burn, Healthy, Paralysis, Poison};
use ability::{EFFECT_SPORE, FLAME_BODY, POISON_POINT, RUN_AWAY, SHIELD_DUST, STATIC};
use item::{COVERT_CLOAK, NO_ITEM, PROTECT_PADS, SAFE_GOGGLES};

fn effect(
    side: Side,
    source: Ability,
    attack: Move,
    ability: Ability,
    item: Item,
    roll: u8,
    expected: Status,
) -> Result<()> {
    let species = match source {
        POISON_POINT => NIDORINO,
        STATIC => MAREEP,
        FLAME_BODY => MAGMAR,
        EFFECT_SPORE => BULBASAUR,
        _ => unreachable!(),
    };
    let attacker = mon(CATERPIE, [attack]).ability(ability).item(item);
    let defender = mon(species, [SPLASH]).ability(source);
    let mut b = battle(side, attacker, defender)?;
    b.roll_in(24, 23)
        .accuracy_roll(side, 0)
        .optional_roll_in(10, roll);
    if source == EFFECT_SPORE {
        b.optional_roll_in(3, 0);
    }
    let t = play(&mut b, side, attack, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    let user = t.after.active(side);
    assert_eq!(user.status, expected);
    assert_eq!(user.item, item);
    assert_eq!(t.after.active(side.other()).status, Healthy);
    Ok(())
}

both_sides!(
    poison_point_affects_contact_on_2,
    effect(POISON_POINT, TACKLE, RUN_AWAY, NO_ITEM, 2, Poison)
);
both_sides!(
    poison_point_does_not_activate_on_3,
    effect(POISON_POINT, TACKLE, RUN_AWAY, NO_ITEM, 3, Healthy)
);
both_sides!(
    poison_point_does_not_affect_water_gun,
    effect(POISON_POINT, WATER_GUN, RUN_AWAY, NO_ITEM, 2, Healthy)
);
both_sides!(
    poison_point_cannot_affect_an_attacker_with_protect_pads,
    effect(POISON_POINT, TACKLE, RUN_AWAY, PROTECT_PADS, 2, Healthy)
);
both_sides!(
    poison_point_affects_an_attacker_with_covert_cloak,
    effect(POISON_POINT, TACKLE, RUN_AWAY, COVERT_CLOAK, 2, Poison)
);
both_sides!(
    poison_point_affects_an_attacker_with_shield_dust,
    effect(POISON_POINT, TACKLE, SHIELD_DUST, NO_ITEM, 2, Poison)
);
both_sides!(
    poison_point_affects_an_attacker_with_goggles,
    effect(POISON_POINT, TACKLE, RUN_AWAY, SAFE_GOGGLES, 2, Poison)
);
both_sides!(
    static_affects_contact_on_2,
    effect(STATIC, TACKLE, RUN_AWAY, NO_ITEM, 2, Paralysis)
);
both_sides!(
    static_does_not_activate_on_3,
    effect(STATIC, TACKLE, RUN_AWAY, NO_ITEM, 3, Healthy)
);
both_sides!(
    static_does_not_affect_water_gun,
    effect(STATIC, WATER_GUN, RUN_AWAY, NO_ITEM, 2, Healthy)
);
both_sides!(
    static_cannot_affect_an_attacker_with_protect_pads,
    effect(STATIC, TACKLE, RUN_AWAY, PROTECT_PADS, 2, Healthy)
);
both_sides!(
    static_affects_an_attacker_with_covert_cloak,
    effect(STATIC, TACKLE, RUN_AWAY, COVERT_CLOAK, 2, Paralysis)
);
both_sides!(
    static_affects_an_attacker_with_shield_dust,
    effect(STATIC, TACKLE, SHIELD_DUST, NO_ITEM, 2, Paralysis)
);
both_sides!(
    static_affects_an_attacker_with_goggles,
    effect(STATIC, TACKLE, RUN_AWAY, SAFE_GOGGLES, 2, Paralysis)
);
both_sides!(
    flame_body_affects_contact_on_2,
    effect(FLAME_BODY, TACKLE, RUN_AWAY, NO_ITEM, 2, Burn)
);
both_sides!(
    flame_body_does_not_activate_on_3,
    effect(FLAME_BODY, TACKLE, RUN_AWAY, NO_ITEM, 3, Healthy)
);
both_sides!(
    flame_body_does_not_affect_water_gun,
    effect(FLAME_BODY, WATER_GUN, RUN_AWAY, NO_ITEM, 2, Healthy)
);
both_sides!(
    flame_body_cannot_affect_an_attacker_with_protect_pads,
    effect(FLAME_BODY, TACKLE, RUN_AWAY, PROTECT_PADS, 2, Healthy)
);
both_sides!(
    flame_body_affects_an_attacker_with_covert_cloak,
    effect(FLAME_BODY, TACKLE, RUN_AWAY, COVERT_CLOAK, 2, Burn)
);
both_sides!(
    flame_body_affects_an_attacker_with_shield_dust,
    effect(FLAME_BODY, TACKLE, SHIELD_DUST, NO_ITEM, 2, Burn)
);
both_sides!(
    flame_body_affects_an_attacker_with_goggles,
    effect(FLAME_BODY, TACKLE, RUN_AWAY, SAFE_GOGGLES, 2, Burn)
);
both_sides!(
    effect_spore_affects_contact_on_2,
    effect(EFFECT_SPORE, TACKLE, RUN_AWAY, NO_ITEM, 2, Poison)
);
both_sides!(
    effect_spore_does_not_activate_on_3,
    effect(EFFECT_SPORE, TACKLE, RUN_AWAY, NO_ITEM, 3, Healthy)
);
both_sides!(
    effect_spore_does_not_affect_water_gun,
    effect(EFFECT_SPORE, WATER_GUN, RUN_AWAY, NO_ITEM, 2, Healthy)
);
both_sides!(
    effect_spore_cannot_affect_an_attacker_with_protect_pads,
    effect(EFFECT_SPORE, TACKLE, RUN_AWAY, PROTECT_PADS, 2, Healthy)
);
both_sides!(
    effect_spore_affects_an_attacker_with_covert_cloak,
    effect(EFFECT_SPORE, TACKLE, RUN_AWAY, COVERT_CLOAK, 2, Poison)
);
both_sides!(
    effect_spore_affects_an_attacker_with_shield_dust,
    effect(EFFECT_SPORE, TACKLE, SHIELD_DUST, NO_ITEM, 2, Poison)
);
both_sides!(
    effect_spore_cannot_affect_an_attacker_with_goggles,
    effect(EFFECT_SPORE, TACKLE, RUN_AWAY, SAFE_GOGGLES, 2, Healthy)
);
