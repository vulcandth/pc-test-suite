use super::*;
use ability::{GLUTTONY, IMMUNITY, SHED_SKIN, UNNERVE};
use item::{LANSAT_BERRY, STARF_BERRY};

fn activate(
    side: Side,
    berry: Item,
    ability: Ability,
    foe: Ability,
    hp: u16,
    eat: bool,
) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH])
        .ability(ability)
        .hp(hp + 40)
        .item(berry);
    let mut b = battle(side, holder, mon(EKANS, [DRAGON_RAGE]).ability(foe))?;
    if berry == STARF_BERRY && eat {
        b.roll_in(5, 0);
    }
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    let user = t.after.active(side);
    assert_eq!(user.hp, hp);
    assert_eq!(user.focused(), eat && berry == LANSAT_BERRY);
    let expected = if eat && berry == STARF_BERRY {
        [2, 0, 0, 0, 0]
    } else {
        [0; 5]
    };
    assert_eq!(stages(user), expected);
    held(&b, side, if eat { NO_ITEM } else { berry })
}

fn select(side: Side, rolls: &[u8], initial: [i8; 5], expected: [i8; 5]) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH])
        .ability(IMMUNITY)
        .hp(98)
        .item(STARF_BERRY);
    let mut setup = builder(side, holder, mon(MEW, [DRAGON_RAGE]));
    for (stat, value) in STATS.into_iter().zip(initial) {
        setup = setup.stage(side, stat, value);
    }
    let mut b = setup.start()?;
    for &pick in rolls {
        b.roll_in(5, pick);
    }
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    let user = t.after.active(side);
    assert_eq!(stages(user), expected);
    assert_eq!([user.stage(Accuracy), user.stage(Evasion)], [0, 0]);
    if initial != expected {
        held(&b, side, NO_ITEM)?;
    }
    Ok(())
}

both_sides!(
    lansat_at_one_quarter,
    activate(LANSAT_BERRY, IMMUNITY, SHED_SKIN, 58, true)
);
both_sides!(
    lansat_above_one_quarter,
    activate(LANSAT_BERRY, IMMUNITY, SHED_SKIN, 59, false)
);
both_sides!(
    lansat_at_half_with_gluttony,
    activate(LANSAT_BERRY, GLUTTONY, SHED_SKIN, 117, true)
);
both_sides!(
    lansat_above_half_with_gluttony,
    activate(LANSAT_BERRY, GLUTTONY, SHED_SKIN, 118, false)
);
both_sides!(
    lansat_at_one_quarter_with_unnerve,
    activate(LANSAT_BERRY, IMMUNITY, UNNERVE, 58, false)
);
both_sides!(
    lansat_at_half_with_unnerve_and_gluttony,
    activate(LANSAT_BERRY, GLUTTONY, UNNERVE, 117, false)
);
both_sides!(
    starf_at_one_quarter,
    activate(STARF_BERRY, IMMUNITY, SHED_SKIN, 58, true)
);
both_sides!(
    starf_above_one_quarter,
    activate(STARF_BERRY, IMMUNITY, SHED_SKIN, 59, false)
);
both_sides!(
    starf_at_half_with_gluttony,
    activate(STARF_BERRY, GLUTTONY, SHED_SKIN, 117, true)
);
both_sides!(
    starf_above_half_with_gluttony,
    activate(STARF_BERRY, GLUTTONY, SHED_SKIN, 118, false)
);
both_sides!(
    starf_at_one_quarter_with_unnerve,
    activate(STARF_BERRY, IMMUNITY, UNNERVE, 58, false)
);
both_sides!(
    starf_at_half_with_unnerve_and_gluttony,
    activate(STARF_BERRY, GLUTTONY, UNNERVE, 117, false)
);
both_sides!(
    starf_caps_attack_at_six,
    select(&[0], [5, 0, 0, 0, 0], [6, 0, 0, 0, 0])
);
both_sides!(
    starf_skips_maximum_attack,
    select(&[0, 1], [6, 0, 0, 0, 0], [6, 2, 0, 0, 0])
);
both_sides!(starf_selects_defense, select(&[1], [0; 5], [0, 2, 0, 0, 0]));
both_sides!(
    starf_caps_defense_at_six,
    select(&[1], [0, 5, 0, 0, 0], [0, 6, 0, 0, 0])
);
both_sides!(
    starf_skips_maximum_defense,
    select(&[1, 2], [0, 6, 0, 0, 0], [0, 6, 2, 0, 0])
);
both_sides!(starf_selects_speed, select(&[2], [0; 5], [0, 0, 2, 0, 0]));
both_sides!(
    starf_caps_speed_at_six,
    select(&[2], [0, 0, 5, 0, 0], [0, 0, 6, 0, 0])
);
both_sides!(
    starf_skips_maximum_speed,
    select(&[2, 3], [0, 0, 6, 0, 0], [0, 0, 6, 2, 0])
);
both_sides!(
    starf_selects_special_attack,
    select(&[3], [0; 5], [0, 0, 0, 2, 0])
);
both_sides!(
    starf_caps_special_attack_at_six,
    select(&[3], [0, 0, 0, 5, 0], [0, 0, 0, 6, 0])
);
both_sides!(
    starf_skips_maximum_special_attack,
    select(&[3, 4], [0, 0, 0, 6, 0], [0, 0, 0, 6, 2])
);
both_sides!(
    starf_selects_special_defense,
    select(&[4], [0; 5], [0, 0, 0, 0, 2])
);
both_sides!(
    starf_caps_special_defense_at_six,
    select(&[4], [0, 0, 0, 0, 5], [0, 0, 0, 0, 6])
);
both_sides!(
    starf_skips_maximum_special_defense,
    select(&[4, 0], [0, 0, 0, 0, 6], [2, 0, 0, 0, 6])
);
both_sides!(
    starf_does_not_raise_accuracy_or_evasion,
    select(&[], [6; 5], [6; 5])
);
