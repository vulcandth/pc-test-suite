use super::*;
use ability::{HYPER_CUTTER, MOLD_BREAKER, STENCH, STICKY_HOLD};
use item::{FLOWER_MAIL, FOCUS_SASH, LIFE_ORB, METAL_COAT, ORAN_BERRY, ROCKY_HELMET};

fn attack(b: &mut Battle, side: Side, move_used: Move) -> Result<Turn> {
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(b, side, move_used, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert!(!t.hits[0].critical);
    Ok(t)
}

// At level 50, Mew has 120 Attack and Grimer has 70 Defense.
// The full damage roll gives 51 HP. The item bonus adds half, rounded down.
fn power(side: Side, ability: Ability, item: Item, damage: u16, kept: Item) -> Result<()> {
    let target = mon(GRIMER, [SPLASH]).ability(ability).item(item);
    let mut b = battle(side, mon(MEW, [KNOCK_OFF]), target)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(t.before.active(side).attack, 120);
    assert_eq!(t.before.active(side.other()).defense, 70);
    assert_eq!(t.hits[0].damage(), damage);
    pair(&b, side, NO_ITEM, kept)
}

fn repeat(side: Side, ability: Ability, damage: u16) -> Result<()> {
    let user = mon(MEW, [KNOCK_OFF]);
    let target = mon(GRIMER, [SPLASH]).ability(ability).item(METAL_COAT);
    let mut b = battle(side, user, target)?;
    let first = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(first.hits[0].damage(), 76);
    let second = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(second.hits[0].damage(), damage);
    Ok(())
}

fn blocked(side: Side, item: Item, damage: u16) -> Result<()> {
    let user = mon(MEW, [SPLASH, KNOCK_OFF]).level(30);
    let target = mon(GRIMER, [SUBSTITUTE, SPLASH]).ability(STENCH).item(item);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(t.hits[0].damage(), 0);
    assert!(t.hits[0].substitute_after > 0);
    assert_eq!(t.hits[0].substitute_damage(), damage);
    held(&b, side.other(), item)
}

fn berry(side: Side, ability: Ability, recovery: u16) -> Result<()> {
    let target = mon(GRIMER, [SPLASH])
        .hp(112)
        .ability(ability)
        .item(ORAN_BERRY);
    let mut b = battle(side, mon(MEW, [KNOCK_OFF]), target)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    let hit = t.hits[0];
    assert_eq!(hit.hp_after, 36);
    assert_eq!(hit.hp_after_items, 36 + recovery);
    assert_eq!(t.after.active(side.other()).hp, 36 + recovery);
    held(&b, side.other(), NO_ITEM)
}

fn sticky(side: Side, source: Ability, hp: u16, kept: Item) -> Result<()> {
    let user = mon(PINSIR, [KNOCK_OFF]).ability(source);
    let holder = mon(GRIMER, [SPLASH])
        .ability(STICKY_HOLD)
        .item(METAL_COAT)
        .hp(hp);
    let mut b = battle(side, user, holder)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(t.hits[0].hp_after == 0, hp == 1);
    held(&b, side.other(), kept)
}

fn helmet(side: Side, movement: Move, hp: u16, kept: Item) -> Result<()> {
    let user = mon(MEW, [movement]).hp(hp);
    let target = mon(SNORLAX, [SPLASH]).item(ROCKY_HELMET);
    let mut b = battle(side, user, target)?;
    let t = attack(&mut b, side, movement)?;
    assert_eq!(t.after.active(side).hp, hp - 29);
    held(&b, side.other(), kept)
}

fn orb(side: Side, hp: u16) -> Result<()> {
    let user = mon(MEW, [KNOCK_OFF]).hp(hp).item(LIFE_ORB);
    let target = mon(SNORLAX, [SPLASH]).item(METAL_COAT);
    let mut b = battle(side, user, target)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(t.after.active(side).hp, hp - 17);
    held(&b, side.other(), NO_ITEM)
}

fn sash(side: Side, item: Item, after: u16) -> Result<()> {
    let target = mon(MAGIKARP, [SPLASH]).level(5).item(item);
    let mut b = battle(side, mon(MEW, [KNOCK_OFF]), target)?;
    let t = attack(&mut b, side, KNOCK_OFF)?;
    assert_eq!(t.after.active(side.other()).hp, after);
    assert_eq!(
        t.hits[0].survival,
        if after == 1 {
            Some(Survival::FocusSash)
        } else {
            None
        }
    );
    held(&b, side.other(), NO_ITEM)
}

both_sides!(
    an_empty_slot_gives_no_bonus,
    power(STENCH, NO_ITEM, 51, NO_ITEM)
);
both_sides!(
    a_removable_item_increases_damage,
    power(STENCH, METAL_COAT, 76, NO_ITEM)
);
both_sides!(
    sticky_hold_keeps_the_bonus_and_the_item,
    power(STICKY_HOLD, METAL_COAT, 76, METAL_COAT)
);
both_sides!(
    sticky_hold_with_no_item_gives_no_bonus,
    power(STICKY_HOLD, NO_ITEM, 51, NO_ITEM)
);
both_sides!(
    protected_mail_gives_no_bonus,
    power(STENCH, FLOWER_MAIL, 51, FLOWER_MAIL)
);
both_sides!(
    a_second_hit_has_no_bonus_after_item_loss,
    repeat(STENCH, 51)
);
both_sides!(
    a_second_hit_keeps_the_bonus_with_sticky_hold,
    repeat(STICKY_HOLD, 76)
);
both_sides!(a_substitute_takes_the_extra_damage, blocked(METAL_COAT, 31));
both_sides!(
    a_substitute_without_an_item_takes_regular_damage,
    blocked(NO_ITEM, 21)
);
both_sides!(
    mail_does_not_increase_substitute_damage,
    blocked(FLOWER_MAIL, 21)
);
both_sides!(the_target_loses_oran_before_recovery, berry(STENCH, 0));
both_sides!(sticky_hold_allows_oran_recovery, berry(STICKY_HOLD, 10));
both_sides!(
    sticky_hold_protects_a_survivor,
    sticky(HYPER_CUTTER, 155, METAL_COAT)
);
both_sides!(
    a_knockout_ends_sticky_hold,
    sticky(HYPER_CUTTER, 1, NO_ITEM)
);
both_sides!(
    mold_breaker_ignores_sticky_hold,
    sticky(MOLD_BREAKER, 155, NO_ITEM)
);
both_sides!(
    rocky_helmet_stays_if_the_attacker_faints,
    helmet(KNOCK_OFF, 29, ROCKY_HELMET)
);
both_sides!(
    one_hp_left_permits_helmet_removal,
    helmet(KNOCK_OFF, 30, NO_ITEM)
);
both_sides!(
    ordinary_contact_keeps_the_helmet,
    helmet(TACKLE, 30, ROCKY_HELMET)
);
both_sides!(life_orb_recoil_after_removal_can_cause_a_knockout, orb(17));
both_sides!(life_orb_recoil_after_removal_can_leave_one_hp, orb(18));
both_sides!(
    focus_sash_can_save_the_holder_before_removal,
    sash(FOCUS_SASH, 1)
);
both_sides!(metal_coat_cannot_save_the_holder, sash(METAL_COAT, 0));
