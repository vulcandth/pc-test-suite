use super::*;
use Status::{Healthy, Sleep};
use ability::{BAD_DREAMS, CUTE_CHARM, HYDRATION, INNER_FOCUS, MAGIC_GUARD, SHED_SKIN, THICK_FAT};
use item::{CHESTO_BERRY, NO_ITEM};

// The side under test can lose HP when the other member has Bad Dreams.
fn loss(t: &Turn, side: Side, hurt: bool) {
    let before = t.before_residual.active(side);
    let after = t.after.active(side);
    let damage = if hurt { before.max_hp / 8 } else { 0 };
    assert_eq!(after.hp, before.hp.saturating_sub(damage));
}

fn sleep(side: Side, count: u8, ability: Ability, other: Ability, hurt: bool) -> Result<()> {
    let user = mon(CLEFAIRY, [SPLASH])
        .ability(ability)
        .status(Sleep(count));
    let mut b = battle(side, user, mon(DROWZEE, [SPLASH]).ability(other))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let expected = if count == 1 {
        Healthy
    } else {
        Sleep(count - 1)
    };
    assert_eq!(t.before_residual.active(side).status, expected);
    loss(&t, side, hurt);
    Ok(())
}

fn rest(side: Side, berry: Item, other: Ability, hurt: bool) -> Result<()> {
    let user = mon(EEVEE, [REST]).item(berry).hp(20);
    let mut b = battle(side, user, mon(DROWZEE, [SPLASH]).ability(other))?;
    let t = play(&mut b, side, REST, SPLASH)?;
    let after = t.before_residual.active(side);
    assert_eq!(
        after.status,
        if berry == NO_ITEM { Sleep(3) } else { Healthy }
    );
    assert_eq!(after.item, NO_ITEM);
    assert_eq!(after.hp, after.max_hp);
    loss(&t, side, hurt);
    Ok(())
}

fn cure(
    side: Side,
    ability: Ability,
    setup: Move,
    roll: Option<u8>,
    expected: Status,
) -> Result<()> {
    let species = if ability == SHED_SKIN { DRATINI } else { SEEL };
    let user = mon(species, [SPLASH]).status(Sleep(3)).ability(ability);
    let mut b = battle(side, user, mon(DROWZEE, [setup]).ability(BAD_DREAMS))?;
    if let Some(n) = roll {
        b.roll_in(10, n);
    }
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(t.before_residual.active(side).status, Sleep(2));
    assert_eq!(t.after.active(side).status, expected);
    loss(&t, side, expected == Sleep(2));
    Ok(())
}

fn last_hp(side: Side, count: u8, fainted: bool) -> Result<()> {
    let user = mon(EEVEE, [SPLASH]).hp(1).status(Sleep(count));
    let mut b = battle(side, user, mon(DROWZEE, [SPLASH]).ability(BAD_DREAMS))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let knockout = if side == Player {
        Outcome::Lost
    } else {
        Outcome::Won
    };
    assert_eq!(
        t.after.outcome,
        if fainted {
            knockout
        } else {
            Outcome::InProgress
        }
    );
    assert_eq!(t.after.active(side).hp, u16::from(!fainted));
    Ok(())
}

fn bench(side: Side, sleeping: bool) -> Result<()> {
    let sleeper = mon(EEVEE, [SPLASH]).status(Sleep(3));
    let awake = mon(CLEFAIRY, [SPLASH]).ability(CUTE_CHARM);
    let team = if sleeping {
        [awake, sleeper]
    } else {
        [sleeper, awake]
    };
    let mut b = battle(side, team, mon(DROWZEE, [SPLASH]).ability(BAD_DREAMS))?;
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    let first = b.party(side, 1)?;
    assert_eq!(first.hp, first.max_hp);
    loss(&t, side, sleeping);
    Ok(())
}

both_sides!(
    last_sleep_turn_costs_one_eighth,
    sleep(2, CUTE_CHARM, BAD_DREAMS, true)
);
both_sides!(
    waking_up_prevents_damage,
    sleep(1, CUTE_CHARM, BAD_DREAMS, false)
);
both_sides!(
    magic_guard_blocks_damage,
    sleep(2, MAGIC_GUARD, BAD_DREAMS, false)
);
both_sides!(
    inner_focus_causes_no_damage,
    sleep(2, CUTE_CHARM, INNER_FOCUS, false)
);
both_sides!(
    rest_activates_bad_dreams_immediately,
    rest(NO_ITEM, BAD_DREAMS, true)
);
both_sides!(
    chesto_berry_prevents_damage_after_rest,
    rest(CHESTO_BERRY, BAD_DREAMS, false)
);
both_sides!(
    rest_keeps_full_hp_without_bad_dreams,
    rest(NO_ITEM, INNER_FOCUS, false)
);
both_sides!(
    hydration_acts_before_bad_dreams_in_rain,
    cure(HYDRATION, RAIN_DANCE, None, Healthy)
);
both_sides!(
    hydration_cannot_prevent_damage_in_clear_weather,
    cure(HYDRATION, SPLASH, None, Sleep(2))
);
both_sides!(
    thick_fat_cannot_prevent_damage_in_rain,
    cure(THICK_FAT, RAIN_DANCE, None, Sleep(2))
);
both_sides!(
    shed_skin_cures_sleep_before_damage_on_2,
    cure(SHED_SKIN, SPLASH, Some(2), Healthy)
);
both_sides!(
    shed_skin_fails_before_damage_on_3,
    cure(SHED_SKIN, SPLASH, Some(3), Sleep(2))
);
both_sides!(a_sleeping_member_faints_at_one_hp, last_hp(2, true));
both_sides!(a_member_wakes_up_at_one_hp, last_hp(1, false));
both_sides!(
    a_sleeping_replacement_loses_hp,
    bench(true),
    ignore_opponent = "A switch changes the other side's battle state. See docs/regressions.md."
);
both_sides!(a_sleeping_member_on_the_bench_keeps_its_hp, bench(false));
