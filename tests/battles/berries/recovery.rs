use super::*;
use ability::{GLUTTONY, IMMUNITY, SHED_SKIN, UNNERVE};
use item::{BERRY_JUICE, FIGY_BERRY, ORAN_BERRY, SITRUS_BERRY};

// Snorlax has 235 HP. A hit removes 40 HP before the item check.
fn recover(
    side: Side,
    berry: Item,
    user: Ability,
    other: Ability,
    hp: u16,
    gain: u16,
) -> Result<()> {
    let holder = mon(SNORLAX, [SPLASH]).hp(hp + 40).ability(user).item(berry);
    let foe = mon(EKANS, [DRAGON_RAGE]).ability(other);
    let mut b = battle(side, holder, foe)?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    let hit = t.hits[0];
    assert_eq!(hit.hp_after, hp);
    assert_eq!(hit.hp_after_items, hp + gain);
    assert_eq!(t.after.active(side).hp, hp + gain);
    held(&b, side, if gain > 0 { NO_ITEM } else { berry })
}

fn limit(side: Side, berry: Item, hp: u16, expected: u16) -> Result<()> {
    let holder = mon(MAGIKARP, [SPLASH]).level(5).hp(hp).item(berry);
    let mut b = battle(side, holder, mon(EKANS, [SPLASH]).ability(SHED_SKIN))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).max_hp, 18);
    assert_eq!(t.after.active(side).hp, expected);
    held(&b, side, if expected > hp { NO_ITEM } else { berry })
}

fn last_hit(side: Side, berry: Item, hp: u16, after: u16) -> Result<()> {
    let holder = mon(MAGIKARP, [SPLASH]).level(20).hp(hp + 40).item(berry);
    let mut b = battle(side, holder, mon(EKANS, [DRAGON_RAGE]).ability(SHED_SKIN))?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.before.active(side).max_hp, 44);
    assert_eq!(t.hits[0].hp_after, hp);
    assert_eq!(t.after.active(side).hp, after);
    held(&b, side, if hp == 0 { berry } else { NO_ITEM })
}

both_sides!(
    oran_activates_at_the_boundary,
    recover(ORAN_BERRY, IMMUNITY, SHED_SKIN, 117, 10)
);
both_sides!(
    oran_stays_one_above_the_boundary,
    recover(ORAN_BERRY, IMMUNITY, SHED_SKIN, 118, 0)
);
both_sides!(
    oran_activates_at_half_with_gluttony,
    recover(ORAN_BERRY, GLUTTONY, SHED_SKIN, 117, 10)
);
both_sides!(
    oran_stays_above_half_with_gluttony,
    recover(ORAN_BERRY, GLUTTONY, SHED_SKIN, 118, 0)
);
both_sides!(
    oran_waits_during_unnerve,
    recover(ORAN_BERRY, IMMUNITY, UNNERVE, 117, 0)
);
both_sides!(
    oran_gluttony_does_not_bypass_unnerve,
    recover(ORAN_BERRY, GLUTTONY, UNNERVE, 117, 0)
);
both_sides!(oran_cannot_exceed_maximum_hp, limit(ORAN_BERRY, 9, 18));
both_sides!(
    oran_stays_one_above_half_on_a_small_target,
    limit(ORAN_BERRY, 10, 10)
);
both_sides!(
    sitrus_activates_at_the_boundary,
    recover(SITRUS_BERRY, IMMUNITY, SHED_SKIN, 117, 58)
);
both_sides!(
    sitrus_stays_one_above_the_boundary,
    recover(SITRUS_BERRY, IMMUNITY, SHED_SKIN, 118, 0)
);
both_sides!(
    sitrus_activates_at_half_with_gluttony,
    recover(SITRUS_BERRY, GLUTTONY, SHED_SKIN, 117, 58)
);
both_sides!(
    sitrus_stays_above_half_with_gluttony,
    recover(SITRUS_BERRY, GLUTTONY, SHED_SKIN, 118, 0)
);
both_sides!(
    sitrus_waits_during_unnerve,
    recover(SITRUS_BERRY, IMMUNITY, UNNERVE, 117, 0)
);
both_sides!(
    sitrus_gluttony_does_not_bypass_unnerve,
    recover(SITRUS_BERRY, GLUTTONY, UNNERVE, 117, 0)
);
both_sides!(
    juice_activates_at_the_boundary,
    recover(BERRY_JUICE, IMMUNITY, SHED_SKIN, 117, 20)
);
both_sides!(
    juice_stays_one_above_the_boundary,
    recover(BERRY_JUICE, IMMUNITY, SHED_SKIN, 118, 0)
);
both_sides!(
    juice_activates_at_half_with_gluttony,
    recover(BERRY_JUICE, GLUTTONY, SHED_SKIN, 117, 20)
);
both_sides!(
    juice_stays_above_half_with_gluttony,
    recover(BERRY_JUICE, GLUTTONY, SHED_SKIN, 118, 0)
);
both_sides!(
    juice_works_through_unnerve,
    recover(BERRY_JUICE, IMMUNITY, UNNERVE, 117, 20)
);
both_sides!(
    juice_still_works_with_gluttony_and_unnerve,
    recover(BERRY_JUICE, GLUTTONY, UNNERVE, 117, 20)
);
both_sides!(juice_cannot_exceed_maximum_hp, limit(BERRY_JUICE, 9, 18));
both_sides!(
    juice_stays_one_above_half_on_a_small_target,
    limit(BERRY_JUICE, 10, 10)
);
both_sides!(
    figy_activates_at_the_boundary,
    recover(FIGY_BERRY, IMMUNITY, SHED_SKIN, 58, 78)
);
both_sides!(
    figy_stays_one_above_the_boundary,
    recover(FIGY_BERRY, IMMUNITY, SHED_SKIN, 59, 0)
);
both_sides!(
    figy_activates_at_half_with_gluttony,
    recover(FIGY_BERRY, GLUTTONY, SHED_SKIN, 117, 78)
);
both_sides!(
    figy_stays_above_half_with_gluttony,
    recover(FIGY_BERRY, GLUTTONY, SHED_SKIN, 118, 0)
);
both_sides!(
    figy_waits_during_unnerve,
    recover(FIGY_BERRY, IMMUNITY, UNNERVE, 58, 0)
);
both_sides!(
    figy_gluttony_does_not_bypass_unnerve,
    recover(FIGY_BERRY, GLUTTONY, UNNERVE, 117, 0)
);
both_sides!(
    oran_does_not_revive_a_fainted_holder,
    last_hit(ORAN_BERRY, 0, 0)
);
both_sides!(oran_works_at_one_hp, last_hit(ORAN_BERRY, 1, 11));
both_sides!(
    sitrus_does_not_revive_a_fainted_holder,
    last_hit(SITRUS_BERRY, 0, 0)
);
both_sides!(sitrus_works_at_one_hp, last_hit(SITRUS_BERRY, 1, 12));
both_sides!(
    juice_does_not_revive_a_fainted_holder,
    last_hit(BERRY_JUICE, 0, 0)
);
both_sides!(juice_works_at_one_hp, last_hit(BERRY_JUICE, 1, 21));
both_sides!(
    figy_does_not_revive_a_fainted_holder,
    last_hit(FIGY_BERRY, 0, 0)
);
both_sides!(figy_works_at_one_hp, last_hit(FIGY_BERRY, 1, 15));
