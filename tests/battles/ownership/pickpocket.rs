use super::*;
use ability::{KEEN_EYE, PICKPOCKET, STENCH, STICKY_HOLD};
use item::{
    BLACK_BELT, FLOWER_MAIL, FOCUS_SASH, LIFE_ORB, METAL_COAT, ORAN_BERRY, PROTECT_PADS,
    SHELL_BELL, SILK_SCARF,
};

fn contact(
    side: Side,
    movement: Move,
    source: Ability,
    given: Item,
    held: Item,
    after: (Item, Item),
) -> Result<()> {
    let user = mon(GRIMER, [movement])
        .ability(source)
        .item(given)
        .level(30);
    let other = mon(SNEASEL, [SPLASH]).ability(PICKPOCKET).item(held);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert!(t.after.active(side.other()).hp > 0);
    pair(&b, side, after.0, after.1)
}

fn take_back(side: Side, ability: Ability, stolen: bool) -> Result<()> {
    let user = mon(MEW, [THIEF]);
    let target = mon(SNEASEL, [SPLASH]).ability(ability).item(METAL_COAT);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, THIEF, SPLASH)?;
    t.messages.assert_contains("stole");
    if stolen {
        t.messages.assert_contains("Pickpocket");
        pair(&b, side, NO_ITEM, METAL_COAT)
    } else {
        t.messages.assert_absent("Pickpocket");
        pair(&b, side, METAL_COAT, NO_ITEM)
    }
}

fn sash(side: Side, ability: Ability, held: Item, takes: bool) -> Result<()> {
    let user = mon(MEW, [TACKLE]).item(METAL_COAT);
    let target = mon(SNEASEL, [SPLASH]).level(5).ability(ability).item(held);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(
        t.after.active(side.other()).hp,
        u16::from(held == FOCUS_SASH)
    );
    if takes {
        pair(&b, side, NO_ITEM, METAL_COAT)
    } else {
        pair(&b, side, METAL_COAT, NO_ITEM)
    }
}

fn effect(side: Side, ability: Ability, item: Item) -> Result<()> {
    let user = mon(MEW, [TACKLE]).item(item).hp(100);
    let target = mon(SNEASEL, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    let hp = if item == SHELL_BELL {
        100 + t.hits[0].damage() / 8
    } else {
        83
    };
    assert_eq!(t.after.active(side).hp, hp);
    if ability == PICKPOCKET {
        pair(&b, side, NO_ITEM, item)
    } else {
        pair(&b, side, item, NO_ITEM)
    }
}

fn kicks(side: Side, ability: Ability) -> Result<()> {
    let user = mon(MEW, [DOUBLE_KICK]).level(30).item(BLACK_BELT);
    let target = mon(SNEASEL, [SPLASH]).ability(ability);
    let mut b = battle(side, user, target)?;
    for _ in 0..2 {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = play(&mut b, side, DOUBLE_KICK, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    assert!(t.hits[1].hp_after > 0);
    assert_eq!(t.hits[0].damage(), t.hits[1].damage());
    if ability == PICKPOCKET {
        pair(&b, side, NO_ITEM, BLACK_BELT)
    } else {
        pair(&b, side, BLACK_BELT, NO_ITEM)
    }
}

both_sides!(
    can_take_a_contact_item,
    contact(TACKLE, STENCH, METAL_COAT, NO_ITEM, (NO_ITEM, METAL_COAT))
);
both_sides!(
    cannot_take_mail,
    contact(TACKLE, STENCH, FLOWER_MAIL, NO_ITEM, (FLOWER_MAIL, NO_ITEM))
);
both_sides!(
    cannot_take_an_empty_slot,
    contact(TACKLE, STENCH, NO_ITEM, NO_ITEM, (NO_ITEM, NO_ITEM))
);
both_sides!(
    cannot_replace_an_existing_item,
    contact(
        TACKLE,
        STENCH,
        METAL_COAT,
        SILK_SCARF,
        (METAL_COAT, SILK_SCARF)
    )
);
both_sides!(
    cannot_take_a_noncontact_item,
    contact(
        WATER_GUN,
        STENCH,
        METAL_COAT,
        NO_ITEM,
        (METAL_COAT, NO_ITEM)
    )
);
both_sides!(
    cannot_ignore_sticky_hold,
    contact(
        TACKLE,
        STICKY_HOLD,
        METAL_COAT,
        NO_ITEM,
        (METAL_COAT, NO_ITEM)
    )
);
both_sides!(
    cannot_take_protective_pads,
    contact(
        TACKLE,
        STENCH,
        PROTECT_PADS,
        NO_ITEM,
        (PROTECT_PADS, NO_ITEM)
    )
);
both_sides!(
    can_take_an_item_after_knock_off,
    contact(
        KNOCK_OFF,
        STENCH,
        METAL_COAT,
        SILK_SCARF,
        (NO_ITEM, METAL_COAT)
    )
);
both_sides!(
    can_take_an_item_after_bug_bite,
    contact(
        BUG_BITE,
        STENCH,
        METAL_COAT,
        ORAN_BERRY,
        (NO_ITEM, METAL_COAT)
    )
);
both_sides!(
    a_berry_that_stays_held_keeps_the_slot_full,
    contact(
        TACKLE,
        STENCH,
        METAL_COAT,
        ORAN_BERRY,
        (METAL_COAT, ORAN_BERRY)
    )
);
both_sides!(takes_back_the_item_from_thief, take_back(PICKPOCKET, true));
both_sides!(
    keen_eye_cannot_take_an_item_back,
    take_back(KEEN_EYE, false)
);
both_sides!(
    can_act_after_a_sash_saves_the_holder,
    sash(PICKPOCKET, FOCUS_SASH, true)
);
both_sides!(cannot_act_on_a_knockout, sash(PICKPOCKET, NO_ITEM, false));
both_sides!(
    a_consumed_sash_alone_cannot_steal,
    sash(KEEN_EYE, FOCUS_SASH, false)
);
both_sides!(
    shell_bell_heals_before_theft,
    effect(PICKPOCKET, SHELL_BELL)
);
both_sides!(shell_bell_heals_without_theft, effect(KEEN_EYE, SHELL_BELL));
both_sides!(life_orb_costs_hp_before_theft, effect(PICKPOCKET, LIFE_ORB));
both_sides!(life_orb_costs_hp_without_theft, effect(KEEN_EYE, LIFE_ORB));
both_sides!(takes_black_belt_after_the_second_kick, kicks(PICKPOCKET));
both_sides!(keen_eye_keeps_the_boost_on_both_kicks, kicks(KEEN_EYE));
