use super::*;
use ability::{HYPER_CUTTER, IRON_BARBS, MOLD_BREAKER, SLUSH_RUSH, STENCH, STICKY_HOLD};
use item::{
    FLOWER_MAIL, FOCUS_SASH, METAL_COAT, ORAN_BERRY, ROCKY_HELMET, SILK_SCARF, SITRUS_BERRY,
};

pub(super) fn strike(b: &mut Battle, side: Side, other: Move) -> Result<Turn> {
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(b, side, THIEF, other)?;
    assert!(t.hits[0].damage() > 0);
    assert!(!t.hits[0].critical);
    Ok(t)
}

fn steal(side: Side, own: Item, other: Item, success: bool) -> Result<()> {
    let user = mon(MEW, [THIEF]).item(own);
    let target = mon(SNORLAX, [SPLASH]).item(other);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, SPLASH)?;
    if success {
        t.messages.assert_contains("stole Metal Coat");
        pair(&b, side, other, NO_ITEM)
    } else {
        t.messages.assert_absent("stole ");
        pair(&b, side, own, other)
    }
}

fn sticky(side: Side, ability: Ability, hp: u16, taken: Item) -> Result<()> {
    let user = mon(PINSIR, [THIEF]).ability(ability);
    let target = mon(GRIMER, [SPLASH])
        .item(METAL_COAT)
        .ability(STICKY_HOLD)
        .hp(hp);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, SPLASH)?;
    assert_eq!(t.hits[0].hp_after == 0, hp == 1);
    if taken == NO_ITEM {
        t.messages.assert_contains("item cannot be stolen!");
    } else {
        t.messages.assert_contains("stole Metal Coat");
    }
    pair(
        &b,
        side,
        taken,
        if taken == NO_ITEM {
            METAL_COAT
        } else {
            NO_ITEM
        },
    )
}

fn contact(side: Side, ability: Ability, item: Item, hp: u16, left: u16) -> Result<()> {
    let user = mon(MEW, [THIEF]).hp(hp);
    let target = mon(SANDSLASH, [SPLASH])
        .form(form::ALOLAN)
        .ability(ability)
        .item(item);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, SPLASH)?;
    assert_eq!(t.after.active(side).hp, left);
    if left == 0 {
        pair(&b, side, NO_ITEM, item)
    } else {
        pair(&b, side, item, NO_ITEM)
    }
}

fn sash(side: Side, item: Item, remaining: u16, taken: Item) -> Result<()> {
    let target = mon(MAGIKARP, [SPLASH]).level(5).item(item);
    let mut b = battle(side, mon(MEW, [THIEF]), target)?;
    let t = strike(&mut b, side, SPLASH)?;
    assert_eq!(t.hits[0].hp_after, remaining);
    pair(&b, side, taken, NO_ITEM)
}

// The full damage roll takes Grimer from 124 to 77 HP.
fn eat(
    side: Side,
    ability: Ability,
    own: Item,
    hp: u16,
    left: u16,
    items: (Item, Item),
) -> Result<()> {
    let user = mon(MEW, [THIEF]).item(own);
    let other = mon(GRIMER, [SPLASH])
        .ability(ability)
        .item(ORAN_BERRY)
        .hp(hp);
    let mut b = battle(side, user, other)?;
    let t = strike(&mut b, side, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 47);
    assert_eq!(t.after.active(side.other()).hp, left);
    pair(&b, side, items.0, items.1)
}

fn recover(side: Side, hp: u16, gain: u16) -> Result<()> {
    let user = mon(MEW, [THIEF]).hp(hp);
    let target = mon(SNORLAX, [SPLASH]).item(SITRUS_BERRY);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).hp, hp + gain);
    pair(
        &b,
        side,
        if gain == 0 { SITRUS_BERRY } else { NO_ITEM },
        NO_ITEM,
    )
}

fn survive(side: Side, item: Item, hp: u16) -> Result<()> {
    let user = mon(MEW, [THIEF]).hp(87);
    let target = mon(MACHOP, [SEISMIC_TOSS]).item(item).level(90);
    let mut b = battle(side, user, target)?;
    let t = strike(&mut b, side, SEISMIC_TOSS)?;
    assert_eq!(t.first, side);
    t.messages.assert_contains("stole ");
    assert_eq!(t.after.active(side).hp, hp);
    Ok(())
}

both_sides!(
    an_empty_slot_permits_theft,
    steal(NO_ITEM, METAL_COAT, true)
);
both_sides!(
    an_occupied_slot_prevents_theft,
    steal(SILK_SCARF, METAL_COAT, false)
);
both_sides!(mail_stays_on_the_target, steal(NO_ITEM, FLOWER_MAIL, false));
both_sides!(
    an_empty_target_gives_no_item,
    steal(NO_ITEM, NO_ITEM, false)
);
both_sides!(
    sticky_hold_protects_a_survivor,
    sticky(HYPER_CUTTER, 155, NO_ITEM)
);
both_sides!(
    a_knockout_ends_sticky_hold,
    sticky(HYPER_CUTTER, 1, METAL_COAT)
);
both_sides!(
    mold_breaker_ignores_sticky_hold,
    sticky(MOLD_BREAKER, 155, METAL_COAT)
);
both_sides!(
    rocky_helmet_stays_on_a_contact_knockout,
    contact(SLUSH_RUSH, ROCKY_HELMET, 29, 0)
);
both_sides!(
    one_hp_left_permits_helmet_theft,
    contact(SLUSH_RUSH, ROCKY_HELMET, 30, 1)
);
both_sides!(
    iron_barbs_prevents_theft_on_a_knockout,
    contact(IRON_BARBS, METAL_COAT, 21, 0)
);
both_sides!(
    one_hp_after_iron_barbs_permits_theft,
    contact(IRON_BARBS, METAL_COAT, 22, 1)
);
both_sides!(
    slush_rush_permits_theft_at_one_hp,
    contact(SLUSH_RUSH, METAL_COAT, 1, 1)
);
both_sides!(
    the_target_can_consume_focus_sash_before_theft,
    sash(FOCUS_SASH, 1, NO_ITEM)
);
both_sides!(
    the_target_loses_metal_coat_on_a_knockout,
    sash(METAL_COAT, 0, METAL_COAT)
);

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn player_thief_takes_oran_before_recovery() -> Result<()> {
    eat(Player, STENCH, NO_ITEM, 124, 77, (ORAN_BERRY, NO_ITEM))
}

both_sides!(
    thief_takes_oran_above_the_recovery_cutoff,
    eat(STENCH, NO_ITEM, 125, 78, (ORAN_BERRY, NO_ITEM))
);
both_sides!(
    sticky_hold_allows_oran_recovery,
    eat(STICKY_HOLD, NO_ITEM, 124, 87, (NO_ITEM, NO_ITEM))
);
both_sides!(
    sticky_hold_keeps_oran_above_the_cutoff,
    eat(STICKY_HOLD, NO_ITEM, 125, 78, (NO_ITEM, ORAN_BERRY))
);
both_sides!(
    an_occupied_slot_allows_oran_recovery,
    eat(STENCH, SILK_SCARF, 124, 87, (SILK_SCARF, NO_ITEM))
);
both_sides!(
    an_occupied_slot_leaves_oran_above_the_cutoff,
    eat(STENCH, SILK_SCARF, 125, 78, (SILK_SCARF, ORAN_BERRY))
);

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn player_stolen_sitrus_heals_at_half_hp_before_splash() -> Result<()> {
    recover(Player, 87, 43)
}

both_sides!(stolen_sitrus_stays_held_one_hp_above_half, recover(88, 0));

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn player_stolen_sitrus_saves_mew_from_seismic_toss() -> Result<()> {
    survive(Player, SITRUS_BERRY, 40)
}

both_sides!(
    stolen_metal_coat_cannot_save_mew_from_seismic_toss,
    survive(METAL_COAT, 0)
);

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn opponent_thief_takes_oran_before_recovery() -> Result<()> {
    eat(Opponent, STENCH, NO_ITEM, 124, 77, (ORAN_BERRY, NO_ITEM))
}

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn opponent_stolen_sitrus_heals_at_half_hp_before_splash() -> Result<()> {
    recover(Opponent, 87, 43)
}

#[test]
#[ignore = "Thief checks the Berry at the wrong time. See docs/regressions.md."]
fn opponent_stolen_sitrus_saves_mew_from_seismic_toss() -> Result<()> {
    survive(Opponent, SITRUS_BERRY, 40)
}
