use super::*;

fn category(side: Side, movement: Move, attack: Move, works: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(WOBBUFFET, [movement]),
        mon(EEVEE, [attack]).level(35),
    )?;
    if !matches!(attack, SEISMIC_TOSS | NIGHT_SHADE | DRAGON_RAGE) {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = play(&mut b, side, movement, attack)?;
    assert_eq!(t.first, side.other());
    let loss = one_hit(&t, side);
    assert!(loss > 0);
    if works {
        answer(&t, side, 2 * loss);
    } else {
        failed(&t, side);
    }
    Ok(())
}

fn zero(side: Side, hp: u16, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(WOBBUFFET, [COUNTER]).hp(hp),
        mon(SCYTHER, [FALSE_SWIPE]),
    )?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, COUNTER, FALSE_SWIPE)?;
    assert_eq!(t.after.active(side).hp, 1);
    answer(&t, side, expected);
    Ok(())
}

fn no_attack(side: Side, movement: Move, attack: Move) -> Result<()> {
    let mut b = battle(side, mon(WOBBUFFET, [movement]), mon(EEVEE, [attack]))?;
    let t = play(&mut b, side, movement, attack)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
    failed(&t, side);
    Ok(())
}

both_sides!(counter_returns_tackle, category(COUNTER, TACKLE, true));
both_sides!(
    mirror_coat_rejects_tackle,
    category(MIRROR_COAT, TACKLE, false)
);
both_sides!(
    counter_rejects_water_gun,
    category(COUNTER, WATER_GUN, false)
);
both_sides!(
    mirror_coat_returns_water_gun,
    category(MIRROR_COAT, WATER_GUN, true)
);
both_sides!(
    counter_returns_seismic_toss,
    category(COUNTER, SEISMIC_TOSS, true)
);
both_sides!(
    mirror_coat_rejects_seismic_toss,
    category(MIRROR_COAT, SEISMIC_TOSS, false)
);
both_sides!(
    counter_rejects_night_shade,
    category(COUNTER, NIGHT_SHADE, false)
);
both_sides!(
    mirror_coat_returns_night_shade,
    category(MIRROR_COAT, NIGHT_SHADE, true)
);
both_sides!(
    counter_rejects_dragon_rage,
    category(COUNTER, DRAGON_RAGE, false)
);
both_sides!(
    mirror_coat_returns_dragon_rage,
    category(MIRROR_COAT, DRAGON_RAGE, true)
);
both_sides!(
    counter_rejects_psystrike,
    category(COUNTER, PSYSTRIKE, false)
);
both_sides!(
    mirror_coat_returns_psystrike,
    category(MIRROR_COAT, PSYSTRIKE, true)
);
both_sides!(false_swipe_at_one_hp_returns_one, zero(1, 1));
both_sides!(false_swipe_at_two_hp_returns_two, zero(2, 2));
both_sides!(false_swipe_at_three_hp_returns_four, zero(3, 4));
both_sides!(counter_fails_after_growl, no_attack(COUNTER, GROWL));
both_sides!(mirror_coat_fails_after_growl, no_attack(MIRROR_COAT, GROWL));
both_sides!(counter_fails_after_splash, no_attack(COUNTER, SPLASH));
both_sides!(
    mirror_coat_fails_after_splash,
    no_attack(MIRROR_COAT, SPLASH)
);
