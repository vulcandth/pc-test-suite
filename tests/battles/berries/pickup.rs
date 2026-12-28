use super::*;
use ability::{PICKUP, QUICK_FEET};
use item::{AIR_BALLOON, FOCUS_SASH, METAL_COAT, ORAN_BERRY, SITRUS_BERRY, WHITE_HERB};

fn collect(
    side: Side,
    ability: Ability,
    accessory: Item,
    berry: Item,
    hp: u16,
    expected: Item,
) -> Result<()> {
    let user = mon(TEDDIURSA, [DRAGON_RAGE])
        .ability(ability)
        .item(accessory);
    let other = mon(EEVEE, [SPLASH]).hp(hp).item(berry);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    let consumed = hp <= 105;
    let gain = if !consumed {
        0
    } else if berry == ORAN_BERRY {
        10
    } else {
        32
    };
    assert_eq!(t.after.active(side.other()).hp, hp - 40 + gain);
    assert_eq!(t.before_residual.active(side).item, accessory);
    held(&b, side.other(), if consumed { NO_ITEM } else { berry })?;
    held(&b, side, expected)
}

fn entry(side: Side, ability: Ability, first: Move, second: Move, expected: Item) -> Result<()> {
    let lead = mon(MAGIKARP, [SPLASH]);
    let user = mon(TEDDIURSA, [SPLASH]).ability(ability);
    let target = mon(MEW, [BELLY_DRUM, SPLASH]).hp(170).item(ORAN_BERRY);
    let mut b = battle(side, [lead, user], target)?;
    let t = play(&mut b, side, SPLASH, first)?;
    assert_eq!(
        t.after.active(side.other()).item,
        if first == BELLY_DRUM {
            NO_ITEM
        } else {
            ORAN_BERRY
        }
    );
    let t = play(&mut b, side, switch(2), second)?;
    let holder = t.after.active(side.other());
    assert_eq!(holder.hp, 93);
    assert_eq!(holder.item, NO_ITEM);
    assert_eq!(t.before_residual.active(side).item, NO_ITEM);
    assert_eq!(t.after.active(side).slot, 2);
    held(&b, side, expected)?;
    assert_eq!(b.party(side, 1)?.item, NO_ITEM);
    Ok(())
}

fn late_space(side: Side, ability: Ability, reply: Move, expected: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [DRAGON_RAGE, SPLASH])
        .ability(ability)
        .item(METAL_COAT);
    let target = mon(EEVEE, [SPLASH, KNOCK_OFF]).item(ORAN_BERRY).hp(100);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    held(&b, side, METAL_COAT)?;
    held(&b, side.other(), NO_ITEM)?;
    let t = play(&mut b, side, SPLASH, reply)?;
    assert_eq!(
        t.before_residual.active(side).item,
        if reply == KNOCK_OFF {
            NO_ITEM
        } else {
            METAL_COAT
        }
    );
    held(&b, side, expected)
}

fn loss(side: Side, move_used: Move, accessory: Item, left: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [move_used]).ability(PICKUP).level(20);
    let target = mon(SNORLAX, [SPLASH]).item(accessory);
    let mut b = battle(side, user, target)?;
    play(&mut b, side, move_used, SPLASH)?;
    held(&b, side.other(), left)?;
    held(&b, side, NO_ITEM)
}

fn herb(side: Side, move_used: Move, expected: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [move_used]).ability(PICKUP);
    let other = mon(EEVEE, [SPLASH]).item(WHITE_HERB);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, move_used, SPLASH)?;
    assert_eq!(t.after.active(side.other()).stage(Attack), 0);
    held(
        &b,
        side.other(),
        if expected == NO_ITEM {
            WHITE_HERB
        } else {
            NO_ITEM
        },
    )?;
    held(&b, side, expected)
}

fn sash(side: Side, ability: Ability, expected: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [DRAGON_RAGE]).ability(ability);
    let target = mon(MAGIKARP, [SPLASH]).level(5).item(FOCUS_SASH);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.hits[0].survival, Some(Survival::FocusSash));
    held(&b, side.other(), NO_ITEM)?;
    held(&b, side, expected)
}

fn wild(side: Side, ability: Ability, expected: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [DRAGON_RAGE]).ability(ability);
    let holder = mon(EEVEE, [SPLASH]).hp(100).item(ORAN_BERRY);
    let mut b = builder(side, user, holder).wild().start()?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.active(side.other()).hp, 70);
    assert_eq!(t.after.active(side.other()).item, NO_ITEM);
    assert_eq!(t.after.active(side).item, expected);
    assert_eq!(b.party(Player, 1)?.item, t.after.player.item);
    Ok(())
}

fn exit(is_wild: bool, ability: Ability, expected: Item) -> Result<()> {
    let user = mon(TEDDIURSA, [DRAGON_RAGE, QUICK_ATTACK])
        .level(90)
        .ability(ability);
    let holder = mon(EEVEE, [SPLASH]).hp(100).item(ORAN_BERRY);
    let setup = Battle::builder(user, holder);
    let mut b = if is_wild { setup.wild() } else { setup }.start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    held(
        &b,
        Player,
        if ability == PICKUP {
            ORAN_BERRY
        } else {
            NO_ITEM
        },
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    // Do not let a new reward hide the item that the player kept.
    if ability == PICKUP {
        b.roll_in(10, 1);
    }
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    Ok(())
}

both_sides!(
    a_new_user_can_collect_on_entry,
    entry(PICKUP, SPLASH, BELLY_DRUM, ORAN_BERRY)
);
both_sides!(
    quick_feet_cannot_collect_on_entry,
    entry(QUICK_FEET, SPLASH, BELLY_DRUM, NO_ITEM)
);
both_sides!(
    quick_feet_cannot_collect_from_the_previous_turn,
    entry(QUICK_FEET, BELLY_DRUM, SPLASH, NO_ITEM)
);
both_sides!(
    a_full_slot_still_prevents_pickup,
    late_space(PICKUP, SPLASH, METAL_COAT)
);
both_sides!(
    a_free_slot_one_turn_late_with_quick_feet,
    late_space(QUICK_FEET, KNOCK_OFF, NO_ITEM)
);
both_sides!(
    knock_off_does_not_leave_a_berry,
    loss(KNOCK_OFF, ORAN_BERRY, NO_ITEM)
);
both_sides!(
    bug_bite_does_not_leave_a_berry,
    loss(BUG_BITE, ORAN_BERRY, NO_ITEM)
);
both_sides!(
    a_popped_balloon_cannot_be_collected,
    loss(TACKLE, AIR_BALLOON, NO_ITEM)
);
both_sides!(
    an_unused_balloon_stays_with_the_holder,
    loss(SPLASH, AIR_BALLOON, AIR_BALLOON)
);
both_sides!(a_used_herb_can_be_collected, herb(GROWL, WHITE_HERB));
both_sides!(an_unused_herb_stays_with_the_holder, herb(SPLASH, NO_ITEM));
both_sides!(a_used_sash_can_be_collected, sash(PICKUP, FOCUS_SASH));
both_sides!(quick_feet_cannot_collect_a_sash, sash(QUICK_FEET, NO_ITEM));
both_sides!(
    oran_is_collected_on_the_turn_of_use,
    collect(PICKUP, NO_ITEM, ORAN_BERRY, 105, ORAN_BERRY)
);
both_sides!(
    oran_cannot_be_collected_above_half_hp,
    collect(PICKUP, NO_ITEM, ORAN_BERRY, 106, NO_ITEM)
);
both_sides!(
    oran_cannot_replace_metal_coat,
    collect(PICKUP, METAL_COAT, ORAN_BERRY, 105, METAL_COAT)
);
both_sides!(
    oran_cannot_be_collected_by_quick_feet,
    collect(QUICK_FEET, NO_ITEM, ORAN_BERRY, 105, NO_ITEM)
);
both_sides!(
    sitrus_is_collected_on_the_turn_of_use,
    collect(PICKUP, NO_ITEM, SITRUS_BERRY, 105, SITRUS_BERRY)
);
both_sides!(
    sitrus_cannot_be_collected_above_half_hp,
    collect(PICKUP, NO_ITEM, SITRUS_BERRY, 106, NO_ITEM)
);
both_sides!(
    sitrus_cannot_replace_metal_coat,
    collect(PICKUP, METAL_COAT, SITRUS_BERRY, 105, METAL_COAT)
);
both_sides!(
    sitrus_cannot_be_collected_by_quick_feet,
    collect(QUICK_FEET, NO_ITEM, SITRUS_BERRY, 105, NO_ITEM)
);

#[test]
#[ignore = "Pickup can take a Berry from an earlier turn. See docs/regressions.md."]
fn player_a_new_user_cannot_collect_from_the_previous_turn() -> Result<()> {
    entry(Player, PICKUP, BELLY_DRUM, SPLASH, NO_ITEM)
}

#[test]
#[ignore = "Pickup can take a Berry from an earlier turn. See docs/regressions.md."]
fn player_a_free_slot_one_turn_late_does_not_allow_pickup() -> Result<()> {
    late_space(Player, PICKUP, KNOCK_OFF, NO_ITEM)
}

#[test]
#[ignore = "Pickup can take a Berry from an earlier turn. See docs/regressions.md."]
fn opponent_a_new_user_cannot_collect_from_the_previous_turn() -> Result<()> {
    entry(Opponent, PICKUP, BELLY_DRUM, SPLASH, NO_ITEM)
}

#[test]
#[ignore = "Pickup can take a Berry from an earlier turn. See docs/regressions.md."]
fn opponent_a_free_slot_one_turn_late_does_not_allow_pickup() -> Result<()> {
    late_space(Opponent, PICKUP, KNOCK_OFF, NO_ITEM)
}

#[test]
fn player_can_collect_in_a_wild_battle() -> Result<()> {
    wild(Player, PICKUP, ORAN_BERRY)
}

#[test]
fn wild_opponent_cannot_collect_a_player_berry() -> Result<()> {
    wild(Opponent, PICKUP, NO_ITEM)
}

#[test]
fn player_quick_feet_cannot_collect_in_a_wild_battle() -> Result<()> {
    wild(Player, QUICK_FEET, NO_ITEM)
}

#[test]
fn wild_quick_feet_cannot_collect_a_player_berry() -> Result<()> {
    wild(Opponent, QUICK_FEET, NO_ITEM)
}

#[test]
fn a_wild_berry_stays_with_the_player_after_victory() -> Result<()> {
    exit(true, PICKUP, ORAN_BERRY)
}

#[test]
fn a_trainer_berry_returns_after_victory() -> Result<()> {
    exit(false, PICKUP, NO_ITEM)
}

#[test]
fn quick_feet_has_no_wild_berry_after_victory() -> Result<()> {
    exit(true, QUICK_FEET, NO_ITEM)
}

#[test]
fn quick_feet_has_no_trainer_berry_after_victory() -> Result<()> {
    exit(false, QUICK_FEET, NO_ITEM)
}
