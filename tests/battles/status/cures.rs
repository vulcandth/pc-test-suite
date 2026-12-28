use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};
use ability::{HYDRATION, ILLUMINATE, NATURAL_CURE, SHED_SKIN, SOUNDPROOF, STATIC, THICK_FAT};

fn switch_out(side: Side, status: Status, ability: Ability, expected: Status) -> Result<()> {
    let user = mon(STARYU, [SPLASH]).status(status).ability(ability);
    let mut b = battle(side, [user, mon(EEVEE, [SPLASH])], mon(MAGIKARP, [SPLASH]))?;
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.before.active(side).status, status);
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(b.party(side, 1)?.status, expected);
    Ok(())
}

fn cure(
    side: Side,
    status: Status,
    ability: Ability,
    roll: Option<u8>,
    expected: Status,
) -> Result<()> {
    let (species, setup) = if ability == SHED_SKIN {
        (DRATINI, SPLASH)
    } else {
        (SEEL, RAIN_DANCE)
    };
    let user = mon(species, [SPLASH]).status(status).ability(ability);
    let mut b = battle(side, user, mon(MAGIKARP, [setup]))?;
    if let Some(value) = roll {
        b.roll_in(10, value);
    }
    if status == Freeze {
        b.roll_in(5, 1);
    }
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(
        t.before_residual.active(side).status,
        if status == Sleep(3) { Sleep(2) } else { status }
    );
    let owner = t.after.active(side);
    assert_eq!(owner.status, expected);
    if expected == Healthy {
        assert_eq!(owner.hp, owner.max_hp);
        assert_eq!(b.party(side, 1)?.status, Healthy);
    }
    Ok(())
}

fn bench(side: Side, status: Status, action: Move, expected: Status) -> Result<()> {
    let team = [mon(MEW, [action]), mon(EEVEE, [SPLASH]).status(status)];
    let mut b = battle(side, team, mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.party(side, 2)?.status, status);
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.messages.contains("A bell chimed!"), action == HEAL_BELL);
    assert_eq!(b.party(side, 2)?.status, expected);
    Ok(())
}

fn sound(side: Side, ability: Ability, action: Move, expected: Status) -> Result<()> {
    let user = mon(ELECTRODE, [SPLASH]).status(Burn).ability(ability);
    let team = [mon(MEW, [action]), user];
    let mut b = battle(side, team, mon(MAGIKARP, [SPLASH]))?;
    play(&mut b, side, action, SPLASH)?;
    assert_eq!(b.party(side, 2)?.status, expected);
    Ok(())
}

fn other_team(side: Side, action: Move, expected: Status) -> Result<()> {
    let partner = mon(SNORLAX, [SPLASH]).status(Burn);
    let user = mon(MEW, [action]).status(Burn);
    let mut b = battle(side, user, partner)?;
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.after.active(side).status, expected);
    assert_eq!(t.after.active(side.other()).status, Burn);
    Ok(())
}

both_sides!(
    natural_cure_removes_sleep_on_the_bench,
    switch_out(Sleep(3), NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_sleep_on_the_bench,
    switch_out(Sleep(3), ILLUMINATE, Sleep(3))
);
both_sides!(
    hydration_removes_sleep_in_rain,
    cure(Sleep(3), HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_sleep_in_rain,
    cure(Sleep(3), THICK_FAT, None, Sleep(2))
);
both_sides!(
    shed_skin_cures_sleep_on_two,
    cure(Sleep(3), SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_sleep_on_three,
    cure(Sleep(3), SHED_SKIN, Some(3), Sleep(2))
);
both_sides!(
    heal_bell_removes_sleep_on_the_bench,
    bench(Sleep(3), HEAL_BELL, Healthy)
);
both_sides!(
    splash_keeps_sleep_on_the_bench,
    bench(Sleep(3), SPLASH, Sleep(3))
);
both_sides!(
    natural_cure_removes_freeze_on_the_bench,
    switch_out(Freeze, NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_freeze_on_the_bench,
    switch_out(Freeze, ILLUMINATE, Freeze)
);
both_sides!(
    hydration_removes_freeze_in_rain,
    cure(Freeze, HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_freeze_in_rain,
    cure(Freeze, THICK_FAT, None, Freeze)
);
both_sides!(
    shed_skin_cures_freeze_on_two,
    cure(Freeze, SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_freeze_on_three,
    cure(Freeze, SHED_SKIN, Some(3), Freeze)
);
both_sides!(
    heal_bell_removes_freeze_on_the_bench,
    bench(Freeze, HEAL_BELL, Healthy)
);
both_sides!(
    splash_keeps_freeze_on_the_bench,
    bench(Freeze, SPLASH, Freeze)
);
both_sides!(
    natural_cure_removes_burn_on_the_bench,
    switch_out(Burn, NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_burn_on_the_bench,
    switch_out(Burn, ILLUMINATE, Burn)
);
both_sides!(
    hydration_removes_burn_in_rain,
    cure(Burn, HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_burn_in_rain,
    cure(Burn, THICK_FAT, None, Burn)
);
both_sides!(
    shed_skin_cures_burn_on_two,
    cure(Burn, SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_burn_on_three,
    cure(Burn, SHED_SKIN, Some(3), Burn)
);
both_sides!(
    heal_bell_removes_burn_on_the_bench,
    bench(Burn, HEAL_BELL, Healthy)
);
both_sides!(splash_keeps_burn_on_the_bench, bench(Burn, SPLASH, Burn));
both_sides!(
    natural_cure_removes_poison_on_the_bench,
    switch_out(Poison, NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_poison_on_the_bench,
    switch_out(Poison, ILLUMINATE, Poison)
);
both_sides!(
    hydration_removes_poison_in_rain,
    cure(Poison, HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_poison_in_rain,
    cure(Poison, THICK_FAT, None, Poison)
);
both_sides!(
    shed_skin_cures_poison_on_two,
    cure(Poison, SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_poison_on_three,
    cure(Poison, SHED_SKIN, Some(3), Poison)
);
both_sides!(
    heal_bell_removes_poison_on_the_bench,
    bench(Poison, HEAL_BELL, Healthy)
);
both_sides!(
    splash_keeps_poison_on_the_bench,
    bench(Poison, SPLASH, Poison)
);
both_sides!(
    natural_cure_removes_bad_poison_on_the_bench,
    switch_out(Toxic, NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_bad_poison_on_the_bench,
    switch_out(Toxic, ILLUMINATE, Toxic)
);
both_sides!(
    hydration_removes_bad_poison_in_rain,
    cure(Toxic, HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_bad_poison_in_rain,
    cure(Toxic, THICK_FAT, None, Toxic)
);
both_sides!(
    shed_skin_cures_bad_poison_on_two,
    cure(Toxic, SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_bad_poison_on_three,
    cure(Toxic, SHED_SKIN, Some(3), Toxic)
);
both_sides!(
    heal_bell_removes_bad_poison_on_the_bench,
    bench(Toxic, HEAL_BELL, Healthy)
);
both_sides!(
    splash_keeps_bad_poison_on_the_bench,
    bench(Toxic, SPLASH, Toxic)
);
both_sides!(
    natural_cure_removes_paralysis_on_the_bench,
    switch_out(Paralysis, NATURAL_CURE, Healthy)
);
both_sides!(
    illuminate_keeps_paralysis_on_the_bench,
    switch_out(Paralysis, ILLUMINATE, Paralysis)
);
both_sides!(
    hydration_removes_paralysis_in_rain,
    cure(Paralysis, HYDRATION, None, Healthy)
);
both_sides!(
    thick_fat_keeps_paralysis_in_rain,
    cure(Paralysis, THICK_FAT, None, Paralysis)
);
both_sides!(
    shed_skin_cures_paralysis_on_two,
    cure(Paralysis, SHED_SKIN, Some(2), Healthy)
);
both_sides!(
    shed_skin_keeps_paralysis_on_three,
    cure(Paralysis, SHED_SKIN, Some(3), Paralysis)
);
both_sides!(
    heal_bell_removes_paralysis_on_the_bench,
    bench(Paralysis, HEAL_BELL, Healthy)
);
both_sides!(
    splash_keeps_paralysis_on_the_bench,
    bench(Paralysis, SPLASH, Paralysis)
);
both_sides!(
    heal_bell_reaches_a_soundproof_reserve,
    sound(SOUNDPROOF, HEAL_BELL, Healthy)
);
both_sides!(
    soundproof_reserve_keeps_burn_after_splash,
    sound(SOUNDPROOF, SPLASH, Burn)
);
both_sides!(
    heal_bell_reaches_a_static_reserve,
    sound(STATIC, HEAL_BELL, Healthy)
);
both_sides!(
    static_reserve_keeps_burn_after_splash,
    sound(STATIC, SPLASH, Burn)
);
both_sides!(
    heal_bell_cures_only_its_own_side,
    other_team(HEAL_BELL, Healthy)
);
both_sides!(splash_keeps_both_burns, other_team(SPLASH, Burn));
