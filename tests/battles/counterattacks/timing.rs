use super::*;

fn previous(side: Side, reply: Move, first: Move, next: Move, expected: u16) -> Result<()> {
    let user = mon(WOBBUFFET, [SPLASH, reply]);
    let mut b = battle(side, user, mon(SNORLAX, [first, next]))?;
    let setup = play(&mut b, side, SPLASH, first)?;
    assert!(one_hit(&setup, side) > 0);
    let t = play(&mut b, side, reply, next)?;
    if next == SPLASH {
        assert_eq!(t.hits_by(side.other()).count(), 0);
    } else {
        assert!(one_hit(&t, side) > 0);
    }
    if expected == 0 {
        failed(&t, side);
    } else {
        answer(&t, side, expected);
    }
    Ok(())
}

fn accuracy(side: Side, reply: Move, first: Move, next: Move, roll: u8, lands: bool) -> Result<()> {
    let user = mon(WOBBUFFET, [SMOKESCREEN, reply]);
    let mut b = battle(side, user, mon(EEVEE, [first, next]))?;
    let setup = play(&mut b, side, SMOKESCREEN, first)?;
    let initial = one_hit(&setup, side);
    assert!(initial > 0);
    assert_eq!(setup.after.active(side.other()).stage(Accuracy), -1);
    b.accuracy_roll(side.other(), roll);
    let t = play(&mut b, side, reply, next)?;
    assert_eq!(
        t.accuracy_checks[0],
        AccuracyCheck {
            user: side.other(),
            movement: next,
            limit: 75,
            roll
        }
    );
    if lands {
        let loss = one_hit(&t, side);
        assert!(loss > 0);
        assert_ne!(initial, loss);
        answer(&t, side, 2 * loss);
    } else {
        assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
        failed(&t, side);
    }
    Ok(())
}

fn poison(side: Side, reply: Move, attack: Move, expected: u16) -> Result<()> {
    let user = mon(WOBBUFFET, [SPLASH, reply]).status(Status::Poison);
    let other = if attack == SPLASH {
        mon(SNORLAX, [SPLASH])
    } else {
        mon(SNORLAX, [SPLASH, attack])
    };
    let mut b = battle(side, user, other)?;
    let setup = play(&mut b, side, SPLASH, SPLASH)?;
    assert!(setup.after.active(side).hp < setup.before_residual.active(side).hp);
    let t = play(&mut b, side, reply, attack)?;
    if expected == 0 {
        failed(&t, side);
    } else {
        answer(&t, side, expected);
    }
    Ok(())
}

both_sides!(
    counter_cannot_reuse_a_hit_after_splash,
    previous(COUNTER, SEISMIC_TOSS, SPLASH, 0)
);
both_sides!(
    counter_cannot_reuse_a_hit_after_a_category_change,
    previous(COUNTER, SEISMIC_TOSS, DRAGON_RAGE, 0)
);
both_sides!(
    counter_uses_the_new_category,
    previous(COUNTER, DRAGON_RAGE, SEISMIC_TOSS, 100)
);
both_sides!(
    counter_cannot_reuse_a_hit_after_tackle_misses,
    accuracy(COUNTER, SEISMIC_TOSS, TACKLE, 75, false)
);
both_sides!(
    counter_uses_the_new_damage_when_tackle_hits,
    accuracy(COUNTER, SEISMIC_TOSS, TACKLE, 74, true)
);
both_sides!(
    counter_cannot_return_poison_damage,
    poison(COUNTER, SPLASH, 0)
);
both_sides!(
    counter_excludes_poison_damage_from_the_reply,
    poison(COUNTER, SEISMIC_TOSS, 100)
);
both_sides!(
    mirror_coat_cannot_reuse_a_hit_after_splash,
    previous(MIRROR_COAT, DRAGON_RAGE, SPLASH, 0)
);
both_sides!(
    mirror_coat_cannot_reuse_a_hit_after_a_category_change,
    previous(MIRROR_COAT, DRAGON_RAGE, SEISMIC_TOSS, 0)
);
both_sides!(
    mirror_coat_uses_the_new_category,
    previous(MIRROR_COAT, SEISMIC_TOSS, DRAGON_RAGE, 80)
);
both_sides!(
    mirror_coat_cannot_reuse_a_hit_after_water_gun_misses,
    accuracy(MIRROR_COAT, DRAGON_RAGE, WATER_GUN, 75, false)
);
both_sides!(
    mirror_coat_uses_the_new_damage_when_water_gun_hits,
    accuracy(MIRROR_COAT, DRAGON_RAGE, WATER_GUN, 74, true)
);
both_sides!(
    mirror_coat_cannot_return_poison_damage,
    poison(MIRROR_COAT, SPLASH, 0)
);
both_sides!(
    mirror_coat_excludes_poison_damage_from_the_reply,
    poison(MIRROR_COAT, DRAGON_RAGE, 80)
);
