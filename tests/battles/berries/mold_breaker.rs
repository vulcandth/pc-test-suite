use super::*;
use ability::{CONTRARY, MOLD_BREAKER, MOXIE};
use item::{KEE_BERRY, MARANGABERRY};

fn strike(side: Side, ability: Ability, movement: Move, item: Item) -> Result<Battle> {
    let holder = mon(SHUCKLE, [SPLASH]).item(item).ability(CONTRARY);
    let user = mon(GYARADOS, [movement]).ability(ability);
    let mut b = battle(side, holder, user)?;
    if movement == ICY_WIND {
        b.accuracy_roll(side.other(), 0);
    }
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.hits[0].damage() > 0);
    assert!(t.after.active(side).hp > 0);
    Ok(b)
}

fn speed(side: Side, ability: Ability, movement: Move, berry: Item, expected: i8) -> Result<()> {
    let b = strike(side, ability, movement, berry)?;
    assert_eq!(b.state().active(side).stage(Speed), expected);
    Ok(())
}

fn berry(side: Side, ability: Ability, movement: Move, item: Item, expected: i8) -> Result<()> {
    let b = strike(side, ability, movement, item)?;
    let stat = if movement == BULLDOZE {
        Defense
    } else {
        SpDefense
    };
    held(&b, side, NO_ITEM)?;
    assert_eq!(b.state().active(side).stage(stat), expected);
    Ok(())
}

both_sides!(
    mold_breaker_lowers_speed_with_bulldoze,
    speed(MOLD_BREAKER, BULLDOZE, KEE_BERRY, -1)
);

both_sides!(
    contrary_raises_speed_after_bulldoze,
    speed(MOXIE, BULLDOZE, KEE_BERRY, 1)
);

both_sides!(
    mold_breaker_lets_kee_raise_defense,
    berry(MOLD_BREAKER, BULLDOZE, KEE_BERRY, 1)
);

both_sides!(
    contrary_makes_kee_lower_defense,
    berry(MOXIE, BULLDOZE, KEE_BERRY, -1)
);

both_sides!(
    mold_breaker_leaves_defense_unchanged_without_kee,
    berry(MOLD_BREAKER, BULLDOZE, NO_ITEM, 0)
);

both_sides!(
    mold_breaker_lowers_speed_with_icy_wind,
    speed(MOLD_BREAKER, ICY_WIND, MARANGABERRY, -1)
);

both_sides!(
    contrary_raises_speed_after_icy_wind,
    speed(MOXIE, ICY_WIND, MARANGABERRY, 1)
);

both_sides!(
    mold_breaker_lets_maranga_raise_special_defense,
    berry(MOLD_BREAKER, ICY_WIND, MARANGABERRY, 1)
);

both_sides!(
    contrary_makes_maranga_lower_special_defense,
    berry(MOXIE, ICY_WIND, MARANGABERRY, -1)
);

both_sides!(
    mold_breaker_leaves_special_defense_unchanged_without_maranga,
    berry(MOLD_BREAKER, ICY_WIND, NO_ITEM, 0)
);
