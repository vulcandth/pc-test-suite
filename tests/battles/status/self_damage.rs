use super::*;

// A hit from confusion has 40 power. Use the Attack and Defense of the same member.
// The Generation II rule has no random damage factor.
fn loss(side: Side, user: Mon, stat: Stat, stage: i8, own: bool, expected: u16) -> Result<()> {
    let other = mon(MAGIKARP, [CONFUSE_RAY, SPLASH]).level(5);
    let changed = if own { side } else { side.other() };
    let mut b = builder(side, user, other)
        .stage(changed, stat, stage)
        .start()?;
    b.accuracy_roll(side.other(), 0).rolls([3]);
    let start = play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    assert_eq!(start.first, side);
    assert_eq!(start.after.active(side).confusion_turns, 5);
    b.roll_in(3, 0);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    t.messages
        .assert_order(&["is confused!", "It hurt itself in its confusion!"]);
    let before = t.before.active(side);
    let after = t.before_residual.active(side);
    assert_eq!(before.pp(SPLASH), after.pp(SPLASH));
    assert_eq!(before.hp - after.hp, expected);
    Ok(())
}

fn sample(side: Side, user: Mon, expected: u16) -> Result<()> {
    loss(side, user, Attack, 0, true, expected)
}

fn stage(side: Side, stat: Stat, value: i8, own: bool, expected: u16) -> Result<()> {
    loss(side, mon(MEW, [SPLASH]), stat, value, own, expected)
}

fn barrier(side: Side, setup: Move, roll: u8, amount: u16) -> Result<()> {
    let user = mon(MEW, [SPLASH, setup]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH, CONFUSE_RAY]))?;
    b.accuracy_roll(side.other(), 0).rolls([3]);
    play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    b.roll_in(3, 1);
    let start = play(&mut b, side, setup, SPLASH)?;
    let subject = start.after.active(side);
    match setup {
        REFLECT => assert_eq!(subject.reflect, 4),
        LIGHT_SCREEN => assert_eq!(subject.light_screen, 4),
        SUBSTITUTE => assert!(subject.behind_substitute()),
        _ => unreachable!(),
    }
    b.roll_in(3, roll);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(subject.substitute_hp, after.substitute_hp);
    assert_eq!(subject.hp - after.hp, amount);
    Ok(())
}

both_sides!(plus_2_attack, stage(Attack, 2, true, 37));
both_sides!(minus_2_attack, stage(Attack, -2, true, 10));
both_sides!(plus_6_attack, stage(Attack, 6, true, 72));
both_sides!(minus_6_attack, stage(Attack, -6, true, 6));
both_sides!(plus_2_defense, stage(Defense, 2, true, 10));
both_sides!(minus_2_defense, stage(Defense, -2, true, 37));
both_sides!(plus_6_defense, stage(Defense, 6, true, 6));
both_sides!(minus_6_defense, stage(Defense, -6, true, 72));
both_sides!(plus_2_special_attack, stage(SpAttack, 2, true, 19));
both_sides!(minus_2_special_attack, stage(SpAttack, -2, true, 19));
both_sides!(plus_6_special_attack, stage(SpAttack, 6, true, 19));
both_sides!(minus_6_special_attack, stage(SpAttack, -6, true, 19));
both_sides!(plus_2_special_defense, stage(SpDefense, 2, true, 19));
both_sides!(minus_2_special_defense, stage(SpDefense, -2, true, 19));
both_sides!(plus_6_special_defense, stage(SpDefense, 6, true, 19));
both_sides!(minus_6_special_defense, stage(SpDefense, -6, true, 19));
both_sides!(
    other_members_attack_boost_has_no_effect,
    stage(Attack, 6, false, 19)
);
both_sides!(
    other_members_attack_drop_has_no_effect,
    stage(Attack, -6, false, 19)
);
both_sides!(
    other_members_defense_boost_has_no_effect,
    stage(Defense, 6, false, 19)
);
both_sides!(
    other_members_defense_drop_has_no_effect,
    stage(Defense, -6, false, 19)
);
both_sides!(neutral_stages, sample(mon(MEW, [SPLASH]), 19));
both_sides!(
    burn_does_not_reduce_self_damage,
    sample(mon(MEW, [SPLASH]).status(Status::Burn), 19)
);
both_sides!(
    poison_damage_is_separate,
    sample(mon(MEW, [SPLASH]).status(Status::Poison), 19)
);
both_sides!(
    no_normal_type_bonus,
    sample(mon(EEVEE, [SPLASH]).ability(ability::RUN_AWAY), 20)
);
both_sides!(
    adaptability_cannot_add_a_type_bonus,
    sample(mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY), 20)
);
both_sides!(
    magic_guard_allows_self_damage,
    sample(mon(MEW, [SPLASH]).ability(ability::MAGIC_GUARD), 19)
);
both_sides!(
    technician_does_not_increase_damage,
    sample(mon(MEOWTH, [SPLASH]).ability(ability::TECHNICIAN), 24)
);
both_sides!(
    pickup_gives_ordinary_damage,
    sample(mon(MEOWTH, [SPLASH]).ability(ability::PICKUP), 24)
);
both_sides!(
    huge_power_does_not_increase_damage,
    sample(mon(AZUMARILL, [SPLASH]).ability(ability::HUGE_POWER), 14)
);
both_sides!(
    thick_fat_gives_ordinary_damage,
    sample(mon(AZUMARILL, [SPLASH]).ability(ability::THICK_FAT), 14)
);
both_sides!(
    thick_club_does_not_increase_damage,
    sample(mon(CUBONE, [SPLASH]).item(item::THICK_CLUB), 12)
);
both_sides!(
    cubone_has_ordinary_damage_without_a_club,
    sample(mon(CUBONE, [SPLASH]), 12)
);
both_sides!(
    life_orb_does_not_increase_damage,
    sample(mon(MEW, [SPLASH]).item(item::LIFE_ORB), 19)
);
both_sides!(
    choice_band_does_not_increase_damage,
    sample(mon(MEW, [SPLASH]).item(item::CHOICE_BAND), 19)
);
both_sides!(
    expert_belt_does_not_increase_damage,
    sample(mon(MEW, [SPLASH]).item(item::EXPERT_BELT), 19)
);
both_sides!(
    muscle_band_does_not_increase_damage,
    sample(mon(MEW, [SPLASH]).item(item::MUSCLE_BAND), 19)
);
both_sides!(
    silk_scarf_does_not_increase_damage,
    sample(mon(MEW, [SPLASH]).item(item::SILK_SCARF), 19)
);
both_sides!(reflect_allows_self_damage, barrier(REFLECT, 0, 19));
both_sides!(reflect_no_self_damage_on_one, barrier(REFLECT, 1, 0));
both_sides!(
    light_screen_allows_self_damage,
    barrier(LIGHT_SCREEN, 0, 19)
);
both_sides!(
    light_screen_no_self_damage_on_one,
    barrier(LIGHT_SCREEN, 1, 0)
);
both_sides!(substitute_allows_self_damage, barrier(SUBSTITUTE, 0, 19));
both_sides!(substitute_no_self_damage_on_one, barrier(SUBSTITUTE, 1, 0));
