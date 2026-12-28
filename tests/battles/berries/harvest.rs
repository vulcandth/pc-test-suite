use super::*;
use ability::{CHLOROPHYLL, CLOUD_NINE, HARVEST, PICKUP, QUICK_FEET, SWIFT_SWIM};
use item::{METAL_COAT, ORAN_BERRY, SITRUS_BERRY, WHITE_HERB};

fn weather(
    side: Side,
    action: Move,
    source: Ability,
    foe: Ability,
    roll: Option<u8>,
    expected: Item,
) -> Result<()> {
    let user = mon(EXEGGCUTE, [action])
        .hp(100)
        .item(SITRUS_BERRY)
        .ability(source);
    let other = mon(PSYDUCK, [DRAGON_RAGE]).ability(foe);
    let mut b = battle(side, user, other)?;
    b.accuracy_roll(side.other(), 0);
    if let Some(value) = roll {
        b.rolls([value]);
    }
    let t = play(&mut b, side, action, DRAGON_RAGE)?;
    let before = t.before_residual.active(side);
    assert_eq!(before.item, NO_ITEM);
    assert_eq!(before.hp, 93);
    assert_eq!(t.messages.contains("Harvest"), expected == SITRUS_BERRY);
    held(&b, side, expected)
}

fn retry(side: Side, roll: u8, expected: Item) -> Result<()> {
    let user = mon(EXEGGCUTE, [SPLASH])
        .hp(100)
        .item(ORAN_BERRY)
        .ability(HARVEST);
    let other = mon(MEW, [DRAGON_RAGE, SPLASH]);
    let mut b = battle(side, user, other)?;
    b.accuracy_roll(side.other(), 0).rolls([128]);
    let first = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(first.after.active(side).hp, 70);
    held(&b, side, NO_ITEM)?;
    b.rolls([roll]);
    play(&mut b, side, SPLASH, SPLASH)?;
    held(&b, side, expected)
}

fn again(side: Side, hp: u16, gain: u16, after: Item) -> Result<()> {
    let user = mon(EXEGGCUTE, [SUNNY_DAY])
        .hp(hp)
        .item(ORAN_BERRY)
        .ability(HARVEST);
    let mut b = battle(side, user, mon(MEW, [DRAGON_RAGE]))?;
    let t = play(&mut b, side, SUNNY_DAY, DRAGON_RAGE)?;
    assert_eq!(t.before_residual.active(side).hp, hp - 30);
    assert_eq!(t.after.active(side).hp, hp - 30 + gain);
    assert_eq!(
        t.messages
            .as_slice()
            .iter()
            .filter(|s| s.contains("Harvest"))
            .count(),
        1
    );
    held(&b, side, after)
}

// A consumed item cannot go to both members.
fn collect(
    side: Side,
    level: u8,
    ability: Ability,
    item: Item,
    kept: Item,
    picked: Item,
) -> Result<()> {
    let user = mon(EXEGGCUTE, [SUNNY_DAY])
        .hp(100)
        .item(ORAN_BERRY)
        .ability(HARVEST);
    let other = mon(TEDDIURSA, [DRAGON_RAGE])
        .level(level)
        .ability(ability)
        .item(item);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, SUNNY_DAY, DRAGON_RAGE)?;
    assert_eq!(t.first, if level > 50 { side.other() } else { side });
    assert_eq!(t.before_residual.active(side).item, NO_ITEM);
    held(&b, side, kept)?;
    held(&b, side.other(), picked)
}

fn herb(side: Side, reply: Move, expected: Item) -> Result<()> {
    let user = mon(EXEGGCUTE, [SUNNY_DAY])
        .ability(HARVEST)
        .item(WHITE_HERB);
    let mut b = battle(side, user, mon(MEW, [reply]))?;
    let t = play(&mut b, side, SUNNY_DAY, reply)?;
    assert_eq!(t.before_residual.active(side).item, expected);
    t.messages.assert_absent("Harvest");
    held(&b, side, expected)
}

fn theft(side: Side, reply: Move, expected: Item) -> Result<()> {
    let user = mon(EXEGGCUTE, [SUNNY_DAY])
        .ability(HARVEST)
        .item(ORAN_BERRY);
    let mut b = battle(side, user, mon(MAGIKARP, [reply]).level(5))?;
    let t = play(&mut b, side, SUNNY_DAY, reply)?;
    assert_eq!(t.before_residual.active(side).item, expected);
    t.messages.assert_absent("Harvest");
    held(&b, side, expected)
}

both_sides!(
    clear_restores_on_127,
    weather(SPLASH, HARVEST, SWIFT_SWIM, Some(127), SITRUS_BERRY)
);
both_sides!(
    clear_fails_on_128,
    weather(SPLASH, HARVEST, SWIFT_SWIM, Some(128), NO_ITEM)
);
both_sides!(
    rain_restores_on_127,
    weather(RAIN_DANCE, HARVEST, SWIFT_SWIM, Some(127), SITRUS_BERRY)
);
both_sides!(
    rain_fails_on_128,
    weather(RAIN_DANCE, HARVEST, SWIFT_SWIM, Some(128), NO_ITEM)
);
both_sides!(
    hail_restores_on_127,
    weather(HAIL, HARVEST, SWIFT_SWIM, Some(127), SITRUS_BERRY)
);
both_sides!(
    hail_fails_on_128,
    weather(HAIL, HARVEST, SWIFT_SWIM, Some(128), NO_ITEM)
);
both_sides!(
    sand_restores_on_127,
    weather(SANDSTORM, HARVEST, SWIFT_SWIM, Some(127), SITRUS_BERRY)
);
both_sides!(
    sand_fails_on_128,
    weather(SANDSTORM, HARVEST, SWIFT_SWIM, Some(128), NO_ITEM)
);
both_sides!(
    sun_always_restores_the_berry,
    weather(SUNNY_DAY, HARVEST, SWIFT_SWIM, None, SITRUS_BERRY)
);
both_sides!(
    sun_cannot_restore_a_berry_without_harvest,
    weather(SUNNY_DAY, CHLOROPHYLL, SWIFT_SWIM, None, NO_ITEM)
);
both_sides!(
    cloud_nine_allows_a_success_on_127,
    weather(SUNNY_DAY, HARVEST, CLOUD_NINE, Some(127), SITRUS_BERRY)
);
both_sides!(
    cloud_nine_allows_a_failure_on_128,
    weather(SUNNY_DAY, HARVEST, CLOUD_NINE, Some(128), NO_ITEM)
);
both_sides!(
    harvest_can_try_again_on_the_next_turn,
    retry(127, ORAN_BERRY)
);
both_sides!(harvest_can_fail_twice, retry(128, NO_ITEM));
both_sides!(
    the_holder_eats_the_restored_berry_at_half_hp,
    again(97, 10, NO_ITEM)
);
both_sides!(
    the_holder_keeps_the_restored_berry_above_half_hp,
    again(98, 0, ORAN_BERRY)
);
both_sides!(only_one_berry_can_grow_in_a_turn, again(75, 10, NO_ITEM));
both_sides!(
    a_faster_harvest_leaves_nothing_for_pickup,
    collect(30, PICKUP, NO_ITEM, ORAN_BERRY, NO_ITEM)
);
both_sides!(
    a_faster_pickup_leaves_nothing_for_harvest,
    collect(70, PICKUP, NO_ITEM, NO_ITEM, ORAN_BERRY)
);
both_sides!(
    a_full_item_slot_prevents_pickup,
    collect(70, PICKUP, METAL_COAT, ORAN_BERRY, METAL_COAT)
);
both_sides!(
    quick_feet_cannot_take_the_berry,
    collect(70, QUICK_FEET, NO_ITEM, ORAN_BERRY, NO_ITEM)
);
both_sides!(a_used_white_herb_cannot_grow, herb(GROWL, NO_ITEM));
both_sides!(an_unused_white_herb_remains, herb(SPLASH, WHITE_HERB));
both_sides!(
    a_berry_lost_to_knock_off_cannot_grow,
    theft(KNOCK_OFF, NO_ITEM)
);
both_sides!(
    a_berry_eaten_by_the_attacker_cannot_grow,
    theft(BUG_BITE, NO_ITEM)
);
both_sides!(
    a_weak_hit_leaves_the_berry_in_place,
    theft(TACKLE, ORAN_BERRY)
);
