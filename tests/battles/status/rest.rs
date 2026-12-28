use super::*;
use Status::{Burn, Healthy, Paralysis, Poison, Sleep, Toxic};
use ability::{ANGER_POINT, HYDRATION, INNER_FOCUS, INSOMNIA, SHED_SKIN, THICK_FAT, VITAL_SPIRIT};
use item::{ASPEAR_BERRY, CHESTO_BERRY, LUM_BERRY, NO_ITEM};

fn heal(side: Side, status: Status, full: bool) -> Result<()> {
    let mut user = mon(EEVEE, [REST]).status(status);
    if !full {
        user = user.hp(1);
    }
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]).level(5))?;
    if status == Paralysis {
        b.rolls([64]);
    }
    let t = play(&mut b, side, REST, SPLASH)?;
    let before = t.before.active(side);
    let after = t.before_residual.active(side);
    assert_eq!(before.status, status);
    assert_eq!(after.status, if full { status } else { Sleep(3) });
    assert_eq!(after.hp, before.max_hp);
    assert_eq!(after.pp(REST), before.pp(REST) - 1);
    if !full {
        let member = b.party(side, 1)?;
        assert_eq!(member.status, Sleep(3));
        assert_eq!(member.hp, before.max_hp);
    }
    Ok(())
}

fn ability(side: Side, species: Species, ability: Ability, expected: Status) -> Result<()> {
    let user = mon(species, [REST]).status(Poison).hp(50).ability(ability);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    let t = play(&mut b, side, REST, SPLASH)?;
    let after = t.before_residual.active(side);
    assert_eq!(after.status, expected);
    assert_eq!(after.hp, if expected == Poison { 50 } else { after.max_hp });
    Ok(())
}

fn berry(side: Side, item: Item, expected: Status, kept: Item) -> Result<()> {
    let user = mon(EEVEE, [REST]).hp(1).item(item);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]).level(5))?;
    let t = play(&mut b, side, REST, SPLASH)?;
    assert_eq!(t.first, side);
    let after = t.after_first.active(side);
    assert_eq!(after.status, expected);
    assert_eq!(after.hp, after.max_hp);
    assert_eq!(after.item, kept);
    assert_eq!(b.party(side, 1)?.item, kept);
    Ok(())
}

fn rain(side: Side, ability: Ability, setup: Move, expected: Status) -> Result<()> {
    let user = mon(SEEL, [REST]).hp(1).ability(ability);
    let mut b = battle(side, user, mon(ELECTRODE, [setup]))?;
    let t = play(&mut b, side, REST, setup)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.before_residual.active(side).status, Sleep(3));
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn shed_skin(side: Side, value: u8, expected: Status) -> Result<()> {
    let user = mon(DRATINI, [REST]).hp(1).ability(SHED_SKIN);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    b.roll_in(10, value);
    let t = play(&mut b, side, REST, SPLASH)?;
    assert_eq!(t.before_residual.active(side).status, Sleep(3));
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn called(side: Side, sleep: u8, expected: Status, heal: bool) -> Result<()> {
    let user = mon(EEVEE, [SLEEP_TALK, DIG, FLY, REST])
        .status(Sleep(sleep))
        .hp(50);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    let movement = if sleep == 1 { REST } else { SLEEP_TALK };
    let t = play(&mut b, side, movement, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.status, expected);
    assert_eq!(after.hp, if heal { after.max_hp } else { 50 });
    t.messages.assert_contains("used Rest!");
    Ok(())
}

both_sides!(one_hp_allows_rest, heal(Healthy, false));
both_sides!(full_hp_keeps_healthy, heal(Healthy, true));
both_sides!(rest_replaces_paralysis_at_one_hp, heal(Paralysis, false));
both_sides!(full_hp_keeps_paralysis, heal(Paralysis, true));
both_sides!(rest_replaces_poison_at_one_hp, heal(Poison, false));
both_sides!(full_hp_keeps_poison, heal(Poison, true));
both_sides!(rest_replaces_bad_poison_at_one_hp, heal(Toxic, false));
both_sides!(full_hp_keeps_bad_poison, heal(Toxic, true));
both_sides!(rest_replaces_burn_at_one_hp, heal(Burn, false));
both_sides!(full_hp_keeps_burn, heal(Burn, true));
both_sides!(insomnia_prevents_rest, ability(DROWZEE, INSOMNIA, Poison));
both_sides!(
    inner_focus_allows_rest,
    ability(DROWZEE, INNER_FOCUS, Sleep(3))
);
both_sides!(
    vital_spirit_prevents_rest,
    ability(MANKEY, VITAL_SPIRIT, Poison)
);
both_sides!(
    anger_point_allows_rest,
    ability(MANKEY, ANGER_POINT, Sleep(3))
);
both_sides!(
    chesto_berry_cures_sleep_immediately,
    berry(CHESTO_BERRY, Healthy, NO_ITEM)
);
both_sides!(
    lum_berry_cures_sleep_immediately,
    berry(LUM_BERRY, Healthy, NO_ITEM)
);
both_sides!(
    aspear_berry_remains_with_the_sleeping_user,
    berry(ASPEAR_BERRY, Sleep(3), ASPEAR_BERRY)
);
both_sides!(
    no_item_leaves_the_user_asleep,
    berry(NO_ITEM, Sleep(3), NO_ITEM)
);
both_sides!(
    hydration_cures_sleep_in_rain,
    rain(HYDRATION, RAIN_DANCE, Healthy)
);
both_sides!(
    hydration_keeps_sleep_in_clear_weather,
    rain(HYDRATION, SPLASH, Sleep(3))
);
both_sides!(
    thick_fat_keeps_sleep_in_rain,
    rain(THICK_FAT, RAIN_DANCE, Sleep(3))
);
both_sides!(shed_skin_cures_sleep_on_2, shed_skin(2, Healthy));
both_sides!(shed_skin_keeps_sleep_on_3, shed_skin(3, Sleep(3)));
both_sides!(sleep_talk_cannot_reset_rest, called(3, Sleep(2), false));
both_sides!(rest_works_on_the_wake_turn, called(1, Sleep(3), true));
