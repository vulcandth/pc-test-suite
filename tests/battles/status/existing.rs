use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};

fn effect(side: Side, start: Status, attack: Move, expected: Status) -> Result<()> {
    // Eevee acts first even with paralysis. One sleep tick can pass before the hit.
    let user = mon(EEVEE, [SPLASH])
        .level(65)
        .ability(ability::ADAPTABILITY)
        .status(start);
    let other = mon(MACHOP, [attack]).level(20).ability(ability::NO_GUARD);
    let mut b = battle(side, user, other)?;
    if start == Freeze {
        b.roll_in(5, 1);
    }
    let secondary = matches!(attack, ICE_BEAM | THUNDERBOLT | POISON_JAB | EMBER);
    if secondary {
        b.roll_in(100, 0);
    }
    if attack == SING && start == Healthy {
        b.roll_in(3, 0);
    }
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.first, side);
    if secondary {
        assert!(t.hits[0].damage() > 0);
    }
    assert_eq!(t.after.active(side).status, expected);
    if attack == CONFUSE_RAY {
        assert!(t.after.active(side).confused());
    }
    Ok(())
}

both_sides!(sing_on_a_healthy_target, effect(Healthy, SING, Sleep(2)));
both_sides!(sing_on_an_asleep_target, effect(Sleep(2), SING, Sleep(1)));
both_sides!(sing_on_a_burned_target, effect(Burn, SING, Burn));
both_sides!(sing_on_a_frozen_target, effect(Freeze, SING, Freeze));
both_sides!(
    sing_on_a_paralyzed_target,
    effect(Paralysis, SING, Paralysis)
);
both_sides!(sing_on_a_poisoned_target, effect(Poison, SING, Poison));
both_sides!(sing_on_a_badly_poisoned_target, effect(Toxic, SING, Toxic));
both_sides!(glare_on_a_healthy_target, effect(Healthy, GLARE, Paralysis));
both_sides!(glare_on_an_asleep_target, effect(Sleep(2), GLARE, Sleep(1)));
both_sides!(glare_on_a_burned_target, effect(Burn, GLARE, Burn));
both_sides!(glare_on_a_frozen_target, effect(Freeze, GLARE, Freeze));
both_sides!(glare_on_a_poisoned_target, effect(Poison, GLARE, Poison));
both_sides!(
    glare_on_a_badly_poisoned_target,
    effect(Toxic, GLARE, Toxic)
);
both_sides!(
    will_o_wisp_on_a_healthy_target,
    effect(Healthy, WILL_O_WISP, Burn)
);
both_sides!(
    will_o_wisp_on_an_asleep_target,
    effect(Sleep(2), WILL_O_WISP, Sleep(1))
);
both_sides!(
    will_o_wisp_on_a_frozen_target,
    effect(Freeze, WILL_O_WISP, Freeze)
);
both_sides!(
    will_o_wisp_on_a_paralyzed_target,
    effect(Paralysis, WILL_O_WISP, Paralysis)
);
both_sides!(
    will_o_wisp_on_a_poisoned_target,
    effect(Poison, WILL_O_WISP, Poison)
);
both_sides!(
    will_o_wisp_on_a_badly_poisoned_target,
    effect(Toxic, WILL_O_WISP, Toxic)
);
both_sides!(
    poisonpowder_on_a_healthy_target,
    effect(Healthy, POISONPOWDER, Poison)
);
both_sides!(
    poisonpowder_on_an_asleep_target,
    effect(Sleep(2), POISONPOWDER, Sleep(1))
);
both_sides!(
    poisonpowder_on_a_burned_target,
    effect(Burn, POISONPOWDER, Burn)
);
both_sides!(
    poisonpowder_on_a_frozen_target,
    effect(Freeze, POISONPOWDER, Freeze)
);
both_sides!(
    poisonpowder_on_a_paralyzed_target,
    effect(Paralysis, POISONPOWDER, Paralysis)
);
both_sides!(
    poisonpowder_on_a_badly_poisoned_target,
    effect(Toxic, POISONPOWDER, Toxic)
);
both_sides!(toxic_on_a_healthy_target, effect(Healthy, TOXIC, Toxic));
both_sides!(toxic_on_an_asleep_target, effect(Sleep(2), TOXIC, Sleep(1)));
both_sides!(toxic_on_a_burned_target, effect(Burn, TOXIC, Burn));
both_sides!(toxic_on_a_frozen_target, effect(Freeze, TOXIC, Freeze));
both_sides!(
    toxic_on_a_paralyzed_target,
    effect(Paralysis, TOXIC, Paralysis)
);
both_sides!(toxic_on_a_poisoned_target, effect(Poison, TOXIC, Poison));
both_sides!(
    ice_beam_on_a_healthy_target,
    effect(Healthy, ICE_BEAM, Freeze)
);
both_sides!(
    ice_beam_on_an_asleep_target,
    effect(Sleep(2), ICE_BEAM, Sleep(1))
);
both_sides!(ice_beam_on_a_burned_target, effect(Burn, ICE_BEAM, Burn));
both_sides!(
    ice_beam_on_a_paralyzed_target,
    effect(Paralysis, ICE_BEAM, Paralysis)
);
both_sides!(
    ice_beam_on_a_poisoned_target,
    effect(Poison, ICE_BEAM, Poison)
);
both_sides!(
    ice_beam_on_a_badly_poisoned_target,
    effect(Toxic, ICE_BEAM, Toxic)
);
both_sides!(
    thunderbolt_on_a_healthy_target,
    effect(Healthy, THUNDERBOLT, Paralysis)
);
both_sides!(
    thunderbolt_on_an_asleep_target,
    effect(Sleep(2), THUNDERBOLT, Sleep(1))
);
both_sides!(
    thunderbolt_on_a_burned_target,
    effect(Burn, THUNDERBOLT, Burn)
);
both_sides!(
    thunderbolt_on_a_frozen_target,
    effect(Freeze, THUNDERBOLT, Freeze)
);
both_sides!(
    thunderbolt_on_a_poisoned_target,
    effect(Poison, THUNDERBOLT, Poison)
);
both_sides!(
    thunderbolt_on_a_badly_poisoned_target,
    effect(Toxic, THUNDERBOLT, Toxic)
);
both_sides!(
    poison_jab_on_a_healthy_target,
    effect(Healthy, POISON_JAB, Poison)
);
both_sides!(
    poison_jab_on_an_asleep_target,
    effect(Sleep(2), POISON_JAB, Sleep(1))
);
both_sides!(
    poison_jab_on_a_burned_target,
    effect(Burn, POISON_JAB, Burn)
);
both_sides!(
    poison_jab_on_a_frozen_target,
    effect(Freeze, POISON_JAB, Freeze)
);
both_sides!(
    poison_jab_on_a_paralyzed_target,
    effect(Paralysis, POISON_JAB, Paralysis)
);
both_sides!(
    poison_jab_on_a_badly_poisoned_target,
    effect(Toxic, POISON_JAB, Toxic)
);
both_sides!(ember_on_a_healthy_target, effect(Healthy, EMBER, Burn));
both_sides!(ember_on_an_asleep_target, effect(Sleep(2), EMBER, Sleep(1)));
// Ember thaws the target. This hit cannot replace freeze with a burn.
both_sides!(ember_thaws_a_frozen_target, effect(Freeze, EMBER, Healthy));
both_sides!(
    ember_on_a_paralyzed_target,
    effect(Paralysis, EMBER, Paralysis)
);
both_sides!(ember_on_a_poisoned_target, effect(Poison, EMBER, Poison));
both_sides!(
    ember_on_a_badly_poisoned_target,
    effect(Toxic, EMBER, Toxic)
);
both_sides!(
    confuse_ray_on_a_healthy_target,
    effect(Healthy, CONFUSE_RAY, Healthy)
);
both_sides!(
    confuse_ray_on_an_asleep_target,
    effect(Sleep(2), CONFUSE_RAY, Sleep(1))
);
both_sides!(
    confuse_ray_on_a_burned_target,
    effect(Burn, CONFUSE_RAY, Burn)
);
both_sides!(
    confuse_ray_on_a_frozen_target,
    effect(Freeze, CONFUSE_RAY, Freeze)
);
both_sides!(
    confuse_ray_on_a_paralyzed_target,
    effect(Paralysis, CONFUSE_RAY, Paralysis)
);
both_sides!(
    confuse_ray_on_a_poisoned_target,
    effect(Poison, CONFUSE_RAY, Poison)
);
both_sides!(
    confuse_ray_on_a_badly_poisoned_target,
    effect(Toxic, CONFUSE_RAY, Toxic)
);
