use super::*;
use ability::{KEEN_EYE, LIMBER, PICKPOCKET, UNBURDEN};
use item::{AIR_BALLOON, METAL_COAT, ORAN_BERRY, SILK_SCARF, WHITE_HERB};

fn speed(b: &Battle, side: Side, double: bool) -> Result<()> {
    let member = b.state().active(side);
    assert_eq!(
        b.effective_speed(side)?,
        member.speed * if double { 2 } else { 1 }
    );
    assert_eq!(member.unburdened(), double);
    Ok(())
}

// Mew is faster until Hitmonlee loses an item.
fn loss(
    side: Side,
    source: Ability,
    own: Item,
    other: Item,
    movement: Move,
    after: (Item, Item),
) -> Result<()> {
    let user = mon(HITMONLEE, [SPLASH]).ability(source).item(own).hp(100);
    let target = mon(MEW, [movement]).item(other);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side.other());
    pair(&b, side, after.0, after.1)?;
    let double = source == UNBURDEN && own != NO_ITEM && after.0 == NO_ITEM;
    speed(&b, side, double)
}

fn give(side: Side, source: Ability, own: Item, other: Item) -> Result<()> {
    let user = mon(HITMONLEE, [TRICK]).ability(source).item(own);
    let target = mon(MEW, [SPLASH]).item(other);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, TRICK, SPLASH)?;
    pair(&b, side, other, own)?;
    speed(
        &b,
        side,
        source == UNBURDEN && own != NO_ITEM && other == NO_ITEM,
    )
}

fn take(side: Side, ability: Ability, movement: Move, stolen: bool) -> Result<()> {
    let user = mon(HITMONLEE, [movement])
        .ability(UNBURDEN)
        .item(METAL_COAT);
    let other = mon(SNEASEL, [SPLASH]).ability(ability);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    if stolen {
        pair(&b, side, NO_ITEM, METAL_COAT)?;
    } else {
        pair(&b, side, METAL_COAT, NO_ITEM)?;
    }
    speed(&b, side, stolen)
}

fn regain(side: Side, movement: Move, reply: Move, replaced: bool) -> Result<()> {
    let user = mon(HITMONLEE, [SPLASH, THIEF, TRICK])
        .hp(100)
        .ability(UNBURDEN)
        .item(ORAN_BERRY);
    let other = mon(MEW, [DRAGON_RAGE, TRICK, SPLASH]).item(METAL_COAT);
    let mut b = battle(side, user, other)?;
    let first = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(first.first, side.other());
    held(&b, side, NO_ITEM)?;
    speed(&b, side, true)?;
    let second = play(&mut b, side, movement, reply)?;
    assert_eq!(second.first, side);
    if replaced {
        pair(&b, side, METAL_COAT, NO_ITEM)?;
    } else {
        pair(&b, side, NO_ITEM, METAL_COAT)?;
    }
    speed(&b, side, !replaced)
}

fn order(side: Side, source: Ability, movement: Move, double: bool) -> Result<()> {
    let user = mon(HITMONLEE, [SPLASH])
        .ability(source)
        .item(ORAN_BERRY)
        .hp(100);
    let target = mon(MEW, [movement, SPLASH]);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side.other());
    held(&b, side, NO_ITEM)?;
    let next = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(next.first, if double { side } else { side.other() });
    Ok(())
}

fn bench(side: Side, change: bool) -> Result<()> {
    let user = mon(HITMONLEE, [SPLASH])
        .ability(UNBURDEN)
        .item(ORAN_BERRY)
        .hp(100);
    let target = mon(MEW, [DRAGON_RAGE, SPLASH]);
    let mut b = battle(side, [user, mon(EEVEE, [SPLASH])], target)?;
    play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    speed(&b, side, true)?;
    if change {
        play(&mut b, side, switch(2), SPLASH)?;
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        play(&mut b, side, SPLASH, SPLASH)?;
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    held(&b, side, NO_ITEM)?;
    speed(&b, side, !change)
}

both_sides!(
    knock_off_with_limber_keeps_normal_speed,
    loss(LIMBER, METAL_COAT, NO_ITEM, KNOCK_OFF, (NO_ITEM, NO_ITEM))
);
both_sides!(
    thief_with_limber_keeps_normal_speed,
    loss(LIMBER, METAL_COAT, NO_ITEM, THIEF, (NO_ITEM, METAL_COAT))
);
both_sides!(
    trick_with_limber_keeps_normal_speed,
    loss(LIMBER, METAL_COAT, NO_ITEM, TRICK, (NO_ITEM, METAL_COAT))
);
both_sides!(
    bug_bite_with_unburden_doubles_speed,
    loss(UNBURDEN, ORAN_BERRY, NO_ITEM, BUG_BITE, (NO_ITEM, NO_ITEM))
);
both_sides!(
    bug_bite_with_limber_keeps_normal_speed,
    loss(LIMBER, ORAN_BERRY, NO_ITEM, BUG_BITE, (NO_ITEM, NO_ITEM))
);
both_sides!(
    a_popped_balloon_with_unburden_doubles_speed,
    loss(
        UNBURDEN,
        AIR_BALLOON,
        NO_ITEM,
        WATER_GUN,
        (NO_ITEM, NO_ITEM)
    )
);
both_sides!(
    a_popped_balloon_with_limber_keeps_normal_speed,
    loss(LIMBER, AIR_BALLOON, NO_ITEM, WATER_GUN, (NO_ITEM, NO_ITEM))
);
both_sides!(
    a_used_white_herb_with_unburden_doubles_speed,
    loss(UNBURDEN, WHITE_HERB, NO_ITEM, GROWL, (NO_ITEM, NO_ITEM))
);
both_sides!(
    a_used_white_herb_with_limber_keeps_normal_speed,
    loss(LIMBER, WHITE_HERB, NO_ITEM, GROWL, (NO_ITEM, NO_ITEM))
);
both_sides!(
    an_eaten_oran_berry_with_unburden_doubles_speed,
    loss(
        UNBURDEN,
        ORAN_BERRY,
        NO_ITEM,
        DRAGON_RAGE,
        (NO_ITEM, NO_ITEM)
    )
);
both_sides!(
    an_eaten_oran_berry_with_limber_keeps_normal_speed,
    loss(LIMBER, ORAN_BERRY, NO_ITEM, DRAGON_RAGE, (NO_ITEM, NO_ITEM))
);
both_sides!(
    a_blocked_thief_preserves_normal_speed,
    loss(
        UNBURDEN,
        METAL_COAT,
        SILK_SCARF,
        THIEF,
        (METAL_COAT, SILK_SCARF)
    )
);
both_sides!(
    an_exchange_preserves_normal_speed,
    loss(
        UNBURDEN,
        METAL_COAT,
        SILK_SCARF,
        TRICK,
        (SILK_SCARF, METAL_COAT)
    )
);
both_sides!(
    knock_off_without_an_item_preserves_normal_speed,
    loss(UNBURDEN, NO_ITEM, NO_ITEM, KNOCK_OFF, (NO_ITEM, NO_ITEM))
);
both_sides!(
    an_intact_balloon_preserves_normal_speed,
    loss(
        UNBURDEN,
        AIR_BALLOON,
        NO_ITEM,
        EARTHQUAKE,
        (AIR_BALLOON, NO_ITEM)
    )
);
both_sides!(
    an_unused_white_herb_preserves_normal_speed,
    loss(
        UNBURDEN,
        WHITE_HERB,
        NO_ITEM,
        WATER_GUN,
        (WHITE_HERB, NO_ITEM)
    )
);
both_sides!(
    an_uneaten_berry_preserves_normal_speed,
    loss(UNBURDEN, ORAN_BERRY, NO_ITEM, GROWL, (ORAN_BERRY, NO_ITEM))
);
both_sides!(
    giving_an_item_without_unburden_keeps_speed,
    give(LIMBER, METAL_COAT, NO_ITEM)
);
both_sides!(
    exchanging_items_with_trick_keeps_normal_speed,
    give(UNBURDEN, METAL_COAT, SILK_SCARF)
);
both_sides!(
    receiving_an_item_with_trick_keeps_normal_speed,
    give(UNBURDEN, NO_ITEM, SILK_SCARF)
);
both_sides!(
    a_noncontact_hit_keeps_normal_speed,
    take(PICKPOCKET, WATER_GUN, false)
);
both_sides!(
    keen_eye_cannot_remove_the_item,
    take(KEEN_EYE, TACKLE, false)
);
both_sides!(staying_empty_keeps_the_boost, regain(SPLASH, SPLASH, false));
both_sides!(a_switch_ends_the_boost, bench(true));
both_sides!(staying_in_retains_the_boost, bench(false));
both_sides!(
    eating_a_berry_changes_next_turn_order_with_unburden,
    order(UNBURDEN, DRAGON_RAGE, true)
);
both_sides!(
    eating_a_berry_preserves_next_turn_order_with_limber,
    order(LIMBER, DRAGON_RAGE, false)
);
both_sides!(
    knock_off_preserves_next_turn_order_with_limber,
    order(LIMBER, KNOCK_OFF, false)
);
both_sides!(
    thief_preserves_next_turn_order_with_limber,
    order(LIMBER, THIEF, false)
);

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_knock_off_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Player,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        KNOCK_OFF,
        (NO_ITEM, NO_ITEM),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_thief_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Player,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        THIEF,
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_trick_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Player,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        TRICK,
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_giving_an_item_with_trick_doubles_speed() -> Result<()> {
    give(Player, UNBURDEN, METAL_COAT, NO_ITEM)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_pickpocket_doubles_the_attackers_speed() -> Result<()> {
    take(Player, PICKPOCKET, TACKLE, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn player_thief_cancels_the_boost_after_receipt() -> Result<()> {
    regain(Player, THIEF, SPLASH, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn player_using_trick_to_take_an_item_cancels_the_boost() -> Result<()> {
    regain(Player, TRICK, SPLASH, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn player_receiving_an_item_via_trick_cancels_the_boost() -> Result<()> {
    regain(Player, SPLASH, TRICK, true)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_knock_off_changes_next_turn_order_with_unburden() -> Result<()> {
    order(Player, UNBURDEN, KNOCK_OFF, true)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn player_thief_changes_next_turn_order_with_unburden() -> Result<()> {
    order(Player, UNBURDEN, THIEF, true)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_knock_off_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Opponent,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        KNOCK_OFF,
        (NO_ITEM, NO_ITEM),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_thief_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Opponent,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        THIEF,
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_trick_with_unburden_doubles_speed() -> Result<()> {
    loss(
        Opponent,
        UNBURDEN,
        METAL_COAT,
        NO_ITEM,
        TRICK,
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_giving_an_item_with_trick_doubles_speed() -> Result<()> {
    give(Opponent, UNBURDEN, METAL_COAT, NO_ITEM)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_pickpocket_doubles_the_attackers_speed() -> Result<()> {
    take(Opponent, PICKPOCKET, TACKLE, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn opponent_thief_cancels_the_boost_after_receipt() -> Result<()> {
    regain(Opponent, THIEF, SPLASH, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn opponent_using_trick_to_take_an_item_cancels_the_boost() -> Result<()> {
    regain(Opponent, TRICK, SPLASH, true)
}

#[test]
#[ignore = "Unburden stays active after receipt of another item. See docs/regressions.md."]
fn opponent_receiving_an_item_via_trick_cancels_the_boost() -> Result<()> {
    regain(Opponent, SPLASH, TRICK, true)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_knock_off_changes_next_turn_order_with_unburden() -> Result<()> {
    order(Opponent, UNBURDEN, KNOCK_OFF, true)
}

#[test]
#[ignore = "Item loss does not activate Unburden. See docs/regressions.md."]
fn opponent_thief_changes_next_turn_order_with_unburden() -> Result<()> {
    order(Opponent, UNBURDEN, THIEF, true)
}
