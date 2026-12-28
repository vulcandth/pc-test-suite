use super::*;
use item::{LIFE_ORB, METAL_COAT, SILK_SCARF};

fn thief(side: Side, own: Item, target: Item) -> Result<(Battle, Turn)> {
    let user = mon(MEW, [THIEF]).item(own);
    let foe = mon(SNORLAX, [SPLASH]).item(target);
    let mut b = battle(side, user, foe)?;
    let t = super::thief::strike(&mut b, side, SPLASH)?;
    assert_eq!(t.first, side);
    if own == NO_ITEM {
        pair(&b, side, target, NO_ITEM)?;
    } else {
        pair(&b, side, own, target)?;
    }
    Ok((b, t))
}

fn cost(side: Side, own: Item, target: Item, expected: bool) -> Result<()> {
    let (_battle, t) = thief(side, own, target)?;
    let user = t.before.active(side);
    let loss = if expected { user.max_hp / 10 } else { 0 };
    assert_eq!(user.hp - t.after_first.active(side).hp, loss);
    Ok(())
}

// With 120 Attack and 85 Defense, Thief at 60 power takes 39 HP.
fn damage(side: Side, own: Item, target: Item, boosted: bool) -> Result<()> {
    let (_battle, t) = thief(side, own, target)?;
    let loss = t.hits[0].damage();
    if boosted {
        assert!(loss > 39);
    } else {
        assert_eq!(loss, 39);
    }
    Ok(())
}

both_sides!(
    a_stolen_life_orb_costs_hp_before_the_next_action,
    cost(NO_ITEM, LIFE_ORB, true)
);

both_sides!(
    a_stolen_metal_coat_costs_no_hp,
    cost(NO_ITEM, METAL_COAT, false)
);

both_sides!(
    a_life_orb_that_stays_with_the_target_costs_no_hp,
    cost(SILK_SCARF, LIFE_ORB, false)
);

both_sides!(
    a_life_orb_already_in_use_costs_hp,
    cost(LIFE_ORB, NO_ITEM, true)
);

both_sides!(
    a_stolen_life_orb_does_not_boost_thief,
    damage(NO_ITEM, LIFE_ORB, false)
);

both_sides!(
    a_life_orb_already_in_use_boosts_thief,
    damage(LIFE_ORB, NO_ITEM, true)
);

both_sides!(
    thief_has_normal_damage_without_an_item,
    damage(NO_ITEM, NO_ITEM, false)
);
