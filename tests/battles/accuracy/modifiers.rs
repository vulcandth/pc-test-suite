use super::*;
use ability::*;
use item::{BRIGHTPOWDER, NO_ITEM, WIDE_LENS, ZOOM_LENS};

fn hypnosis(
    ability: Ability,
    lens: Item,
    powder: Item,
    limit: u8,
    roll: u8,
    hit: bool,
) -> Result<()> {
    let mut b = Battle::new(
        mon(BUTTERFREE, [HYPNOSIS]).ability(ability).item(lens),
        mon(SNORLAX, [SPLASH]).item(powder),
    )?;
    let t = b.accuracy_roll(Player, roll).turn(HYPNOSIS, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(
        matches!(t.after_first.opponent.status, Status::Sleep(_)),
        hit
    );
    Ok(())
}

#[test]
fn compound_eyes_last_hit() -> Result<()> {
    hypnosis(COMPOUND_EYES, NO_ITEM, NO_ITEM, 78, 77, true)
}

#[test]
fn compound_eyes_first_miss() -> Result<()> {
    hypnosis(COMPOUND_EYES, NO_ITEM, NO_ITEM, 78, 78, false)
}

#[test]
fn tinted_lens_does_not_increase_accuracy() -> Result<()> {
    hypnosis(TINTED_LENS, NO_ITEM, NO_ITEM, 60, 77, false)
}

#[test]
fn wide_lens_and_compound_eyes_last_hit() -> Result<()> {
    hypnosis(COMPOUND_EYES, WIDE_LENS, NO_ITEM, 85, 84, true)
}

#[test]
fn wide_lens_and_compound_eyes_first_miss() -> Result<()> {
    hypnosis(COMPOUND_EYES, WIDE_LENS, NO_ITEM, 85, 85, false)
}

#[test]
fn wide_lens_alone_cannot_reach_84() -> Result<()> {
    hypnosis(TINTED_LENS, WIDE_LENS, NO_ITEM, 66, 84, false)
}

#[test]
fn bright_powder_and_compound_eyes_last_hit() -> Result<()> {
    hypnosis(COMPOUND_EYES, NO_ITEM, BRIGHTPOWDER, 70, 69, true)
}

#[test]
fn bright_powder_and_compound_eyes_first_miss() -> Result<()> {
    hypnosis(COMPOUND_EYES, NO_ITEM, BRIGHTPOWDER, 70, 70, false)
}

#[test]
fn bright_powder_alone_cannot_reach_69() -> Result<()> {
    hypnosis(TINTED_LENS, NO_ITEM, BRIGHTPOWDER, 54, 69, false)
}

#[test]
fn wide_lens_and_bright_powder_last_hit() -> Result<()> {
    hypnosis(TINTED_LENS, WIDE_LENS, BRIGHTPOWDER, 59, 58, true)
}

#[test]
fn wide_lens_and_bright_powder_first_miss() -> Result<()> {
    hypnosis(TINTED_LENS, WIDE_LENS, BRIGHTPOWDER, 59, 59, false)
}

#[test]
fn wide_lens_and_bright_powder_do_not_cancel() -> Result<()> {
    hypnosis(TINTED_LENS, NO_ITEM, NO_ITEM, 60, 59, true)
}

fn check(mut b: Battle, movement: Move, limit: u8, roll: u8, hit: bool) -> Result<()> {
    let t = b.accuracy_roll(Player, roll).turn(movement, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, limit);
    if movement == SCREECH {
        assert_eq!(t.after.opponent.stage(Defense), if hit { -2 } else { 0 });
    } else {
        assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    }
    Ok(())
}

fn physical(
    ability: Ability,
    movement: Move,
    item: Item,
    limit: u8,
    roll: u8,
    hit: bool,
) -> Result<()> {
    let b = Battle::new(
        mon(NIDORINO, [movement]).ability(ability).item(item),
        mon(SNORLAX, [SPLASH]),
    )?;
    check(b, movement, limit, roll, hit)
}

#[test]
fn hustle_last_physical_hit() -> Result<()> {
    physical(HUSTLE, TACKLE, NO_ITEM, 80, 79, true)
}

#[test]
fn hustle_first_physical_miss() -> Result<()> {
    physical(HUSTLE, TACKLE, NO_ITEM, 80, 80, false)
}

#[test]
fn hustle_ignores_special_moves() -> Result<()> {
    physical(HUSTLE, POWER_GEM, NO_ITEM, 100, 99, true)
}

#[test]
fn rivalry_allows_a_physical_hit_on_99() -> Result<()> {
    physical(RIVALRY, TACKLE, NO_ITEM, 100, 99, true)
}

#[test]
fn hustle_and_wide_lens_last_hit() -> Result<()> {
    physical(HUSTLE, TACKLE, WIDE_LENS, 88, 87, true)
}

#[test]
fn hustle_and_wide_lens_first_miss() -> Result<()> {
    physical(HUSTLE, TACKLE, WIDE_LENS, 88, 88, false)
}

#[test]
fn hustle_does_not_lower_a_status_moves_accuracy() -> Result<()> {
    physical(HUSTLE, SCREECH, NO_ITEM, 85, 84, true)
}

#[test]
fn a_status_move_can_still_miss_with_hustle() -> Result<()> {
    physical(HUSTLE, SCREECH, NO_ITEM, 85, 85, false)
}

fn skin(
    user: Ability,
    target: Ability,
    movement: Move,
    stage: i8,
    limit: u8,
    roll: u8,
    hit: bool,
) -> Result<()> {
    let b = Battle::builder(
        mon(GYARADOS, [movement]).ability(user),
        mon(VENOMOTH, [SPLASH]).ability(target),
    )
    .stage(Player, Accuracy, stage)
    .start()?;
    check(b, movement, limit, roll, hit)
}

#[test]
fn wonder_skin_last_hit() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, 0, 50, 49, true)
}

#[test]
fn wonder_skin_first_miss() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, 0, 50, 50, false)
}

#[test]
fn wonder_skin_does_not_affect_damage() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, POWER_GEM, 0, 100, 99, true)
}

#[test]
fn tinted_lens_does_not_affect_status_moves() -> Result<()> {
    skin(MOXIE, TINTED_LENS, SCREECH, 0, 85, 50, true)
}

#[test]
fn mold_breaker_bypasses_wonder_skin() -> Result<()> {
    skin(MOLD_BREAKER, WONDER_SKIN, SCREECH, 0, 85, 84, true)
}

#[test]
fn mold_breaker_keeps_the_original_limit() -> Result<()> {
    skin(MOLD_BREAKER, WONDER_SKIN, SCREECH, 0, 85, 85, false)
}

#[test]
fn accuracy_boost_follows_wonder_skin_last_hit() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, 1, 66, 65, true)
}

#[test]
fn accuracy_boost_follows_wonder_skin_first_miss() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, 1, 66, 66, false)
}

#[test]
fn accuracy_drop_follows_wonder_skin_last_hit() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, -1, 37, 36, true)
}

#[test]
fn accuracy_drop_follows_wonder_skin_first_miss() -> Result<()> {
    skin(MOXIE, WONDER_SKIN, SCREECH, -1, 37, 37, false)
}

fn zoom(room: bool, item: Item, roll: u8, limit: u8, hit: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [TRICK_ROOM, HYPNOSIS]).item(item),
        mon(SNORLAX, [SPLASH]),
    )?;
    if room {
        b.turn(TRICK_ROOM, SPLASH)?;
    }
    let t = b.accuracy_roll(Player, roll).turn(HYPNOSIS, SPLASH)?;
    assert_eq!(t.first, if room { Opponent } else { Player });
    assert_eq!(t.accuracy_checks[0].limit, limit);
    assert_eq!(matches!(t.after.opponent.status, Status::Sleep(_)), hit);
    Ok(())
}

#[test]
fn zoom_lens_uses_actual_order_in_trick_room() -> Result<()> {
    zoom(true, ZOOM_LENS, 71, 72, true)
}

#[test]
fn zoom_lens_still_has_a_limit_in_trick_room() -> Result<()> {
    zoom(true, ZOOM_LENS, 72, 72, false)
}

#[test]
fn trick_room_alone_does_not_boost_accuracy() -> Result<()> {
    zoom(true, NO_ITEM, 71, 60, false)
}

#[test]
fn zoom_lens_has_no_effect_before_the_target_acts() -> Result<()> {
    zoom(false, ZOOM_LENS, 71, 60, false)
}

#[test]
fn wide_lens_works_before_the_target_acts() -> Result<()> {
    zoom(false, WIDE_LENS, 65, 66, true)
}

#[test]
fn wide_lens_keeps_its_limit_in_trick_room() -> Result<()> {
    zoom(true, WIDE_LENS, 66, 66, false)
}
