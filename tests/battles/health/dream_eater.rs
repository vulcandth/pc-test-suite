use super::*;
use Status::{Healthy, Sleep};
use item::{CHESTO_BERRY, NO_ITEM};

fn timing(
    side: Side,
    status: Status,
    fast: bool,
    action: Move,
    item: Item,
    hit: bool,
) -> Result<()> {
    let user = mon(MEW, [DREAM_EATER]).hp(20);
    let other = mon(EEVEE, [action]).status(status).item(item).hp(100);
    let mut b = builder(side, user, other)
        .stage(side.other(), Speed, if fast { 0 } else { 2 })
        .start()?;
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = play(&mut b, side, DREAM_EATER, action)?;
    assert_eq!(t.first == side, fast);
    assert_eq!(t.hits.len(), usize::from(hit));
    let target = t.after.active(side.other());
    if action == REST {
        assert_eq!(
            target.status,
            if item == NO_ITEM { Sleep(3) } else { Healthy }
        );
        assert_eq!(target.item, NO_ITEM);
    }
    if status == Sleep(1) {
        assert_eq!(target.status, Healthy);
    }
    let damage = if hit {
        let loss = t.hits[0].damage();
        assert!(loss > 1);
        loss
    } else {
        0
    };
    assert_eq!(t.after.active(side).hp, 20 + damage / 2);
    let hp = if action == REST { target.max_hp } else { 100 };
    assert_eq!(target.hp, hp - damage);
    Ok(())
}

fn dark(side: Side, species: Species, hit: bool) -> Result<()> {
    let user = mon(MEW, [DREAM_EATER]).hp(20);
    let other = mon(species, [SPLASH]).status(Sleep(3));
    let mut b = battle(side, user, other)?;
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = play(&mut b, side, DREAM_EATER, SPLASH)?;
    assert_eq!(t.after.active(side.other()).status, Sleep(2));
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.active(side).hp > 20, hit);
    Ok(())
}

both_sides!(
    hits_before_the_target_wakes,
    timing(Sleep(1), true, SPLASH, NO_ITEM, true)
);
both_sides!(
    fails_after_the_target_wakes,
    timing(Sleep(1), false, SPLASH, NO_ITEM, false)
);
both_sides!(
    hits_before_the_last_blocked_turn,
    timing(Sleep(2), true, SPLASH, NO_ITEM, true)
);
both_sides!(
    hits_after_the_last_blocked_turn,
    timing(Sleep(2), false, SPLASH, NO_ITEM, true)
);
both_sides!(
    fails_before_rest_puts_the_target_to_sleep,
    timing(Healthy, true, REST, NO_ITEM, false)
);
both_sides!(
    hits_after_rest_puts_the_target_to_sleep,
    timing(Healthy, false, REST, NO_ITEM, true)
);
both_sides!(
    fails_after_a_chesto_berry_cures_sleep,
    timing(Healthy, false, REST, CHESTO_BERRY, false)
);
both_sides!(
    fails_when_the_target_is_awake,
    timing(Healthy, true, SPLASH, NO_ITEM, false)
);
both_sides!(a_sleeping_dark_type_is_immune, dark(UMBREON, false));
both_sides!(a_sleeping_psychic_type_takes_damage, dark(ESPEON, true));
