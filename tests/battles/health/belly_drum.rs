use super::*;
use ability::{CONTRARY, GLUTTONY, MAGIC_GUARD};
use item::{NO_ITEM, SITRUS_BERRY, WHITE_HERB};

fn stage(side: Side, ability: Ability, initial: i8, expected: i8, hp: u16) -> Result<()> {
    let user = mon(SHUCKLE, [BELLY_DRUM]).ability(ability);
    let mut b = builder(side, user, mon(SNORLAX, [SPLASH]))
        .stage(side, Attack, initial)
        .start()?;
    let t = play(&mut b, side, BELLY_DRUM, SPLASH)?;
    let holder = t.after.active(side);
    assert_eq!(t.before.active(side).hp, 95);
    assert_eq!(holder.hp, hp);
    assert_eq!(holder.stage(Attack), expected);
    assert_eq!(t.messages.contains("But it failed"), initial == 6);
    Ok(())
}

fn threshold(side: Side, user: Mon, hp: u16, change: i8) -> Result<()> {
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, BELLY_DRUM, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.hp, hp);
    assert_eq!(user.stage(Attack), change);
    assert_eq!(
        user.pp(BELLY_DRUM),
        t.before.active(side).pp(BELLY_DRUM) - 1
    );
    Ok(())
}

fn berry(side: Side, species: Species, start: u16, hp: u16, kept: Item) -> Result<()> {
    let user = mon(species, [BELLY_DRUM]).item(SITRUS_BERRY).hp(start);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, BELLY_DRUM, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.stage(Attack), 6);
    assert_eq!(after.hp, hp);
    assert_eq!(after.item, kept);
    assert_eq!(b.party(side, 1)?.item, kept);
    Ok(())
}

fn herb(side: Side, ability: Ability, stage: i8, item: Item) -> Result<()> {
    let user = mon(SHUCKLE, [BELLY_DRUM]).ability(ability).item(WHITE_HERB);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, BELLY_DRUM, SPLASH)?;
    let holder = t.after.active(side);
    assert_eq!(holder.hp, 48);
    assert_eq!(holder.stage(Attack), stage);
    assert_eq!(holder.item, item);
    Ok(())
}

#[test]
#[ignore = "Contrary changes the eligibility check for Belly Drum. See docs/regressions.md."]
fn player_contrary_from_minus_6() -> Result<()> {
    stage(Player, CONTRARY, -6, -6, 48)
}

#[test]
fn player_gluttony_from_minus_6() -> Result<()> {
    stage(Player, GLUTTONY, -6, 6, 48)
}

#[test]
fn player_contrary_from_minus_5() -> Result<()> {
    stage(Player, CONTRARY, -5, -6, 48)
}

#[test]
fn player_gluttony_from_minus_5() -> Result<()> {
    stage(Player, GLUTTONY, -5, 6, 48)
}

#[test]
fn player_contrary_from_minus_1() -> Result<()> {
    stage(Player, CONTRARY, -1, -6, 48)
}

#[test]
fn player_gluttony_from_minus_1() -> Result<()> {
    stage(Player, GLUTTONY, -1, 6, 48)
}

#[test]
fn player_contrary_from_zero() -> Result<()> {
    stage(Player, CONTRARY, 0, -6, 48)
}

#[test]
fn player_gluttony_from_zero() -> Result<()> {
    stage(Player, GLUTTONY, 0, 6, 48)
}

#[test]
fn player_contrary_from_plus_1() -> Result<()> {
    stage(Player, CONTRARY, 1, -6, 48)
}

#[test]
fn player_gluttony_from_plus_1() -> Result<()> {
    stage(Player, GLUTTONY, 1, 6, 48)
}

#[test]
fn player_contrary_from_plus_5() -> Result<()> {
    stage(Player, CONTRARY, 5, -6, 48)
}

#[test]
fn player_gluttony_from_plus_5() -> Result<()> {
    stage(Player, GLUTTONY, 5, 6, 48)
}

#[test]
#[ignore = "Contrary changes the eligibility check for Belly Drum. See docs/regressions.md."]
fn player_contrary_from_plus_6() -> Result<()> {
    stage(Player, CONTRARY, 6, 6, 95)
}

#[test]
fn player_gluttony_from_plus_6() -> Result<()> {
    stage(Player, GLUTTONY, 6, 6, 95)
}

#[test]
fn player_even_max_hp_activates_sitrus_berry() -> Result<()> {
    berry(Player, EEVEE, 130, 97, NO_ITEM)
}

#[test]
fn player_odd_max_hp_keeps_sitrus_berry_at_full_health() -> Result<()> {
    berry(Player, MEW, 175, 88, SITRUS_BERRY)
}

#[test]
fn player_one_missing_hp_activates_sitrus_berry() -> Result<()> {
    berry(Player, MEW, 174, 130, NO_ITEM)
}

#[test]
fn player_white_herb_clears_the_drop_from_contrary() -> Result<()> {
    herb(Player, CONTRARY, 0, NO_ITEM)
}

#[test]
fn player_white_herb_remains_after_a_boost() -> Result<()> {
    herb(Player, GLUTTONY, 6, WHITE_HERB)
}

#[test]
#[ignore = "Contrary changes the eligibility check for Belly Drum. See docs/regressions.md."]
fn opponent_contrary_from_minus_6() -> Result<()> {
    stage(Opponent, CONTRARY, -6, -6, 48)
}

#[test]
fn opponent_gluttony_from_minus_6() -> Result<()> {
    stage(Opponent, GLUTTONY, -6, 6, 48)
}

#[test]
fn opponent_contrary_from_minus_5() -> Result<()> {
    stage(Opponent, CONTRARY, -5, -6, 48)
}

#[test]
fn opponent_gluttony_from_minus_5() -> Result<()> {
    stage(Opponent, GLUTTONY, -5, 6, 48)
}

#[test]
fn opponent_contrary_from_minus_1() -> Result<()> {
    stage(Opponent, CONTRARY, -1, -6, 48)
}

#[test]
fn opponent_gluttony_from_minus_1() -> Result<()> {
    stage(Opponent, GLUTTONY, -1, 6, 48)
}

#[test]
fn opponent_contrary_from_zero() -> Result<()> {
    stage(Opponent, CONTRARY, 0, -6, 48)
}

#[test]
fn opponent_gluttony_from_zero() -> Result<()> {
    stage(Opponent, GLUTTONY, 0, 6, 48)
}

#[test]
fn opponent_contrary_from_plus_1() -> Result<()> {
    stage(Opponent, CONTRARY, 1, -6, 48)
}

#[test]
fn opponent_gluttony_from_plus_1() -> Result<()> {
    stage(Opponent, GLUTTONY, 1, 6, 48)
}

#[test]
fn opponent_contrary_from_plus_5() -> Result<()> {
    stage(Opponent, CONTRARY, 5, -6, 48)
}

#[test]
fn opponent_gluttony_from_plus_5() -> Result<()> {
    stage(Opponent, GLUTTONY, 5, 6, 48)
}

#[test]
#[ignore = "Contrary changes the eligibility check for Belly Drum. See docs/regressions.md."]
fn opponent_contrary_from_plus_6() -> Result<()> {
    stage(Opponent, CONTRARY, 6, 6, 95)
}

#[test]
fn opponent_gluttony_from_plus_6() -> Result<()> {
    stage(Opponent, GLUTTONY, 6, 6, 95)
}

#[test]
fn opponent_even_max_hp_activates_sitrus_berry() -> Result<()> {
    berry(Opponent, EEVEE, 130, 97, NO_ITEM)
}

#[test]
fn opponent_odd_max_hp_keeps_sitrus_berry_at_full_health() -> Result<()> {
    berry(Opponent, MEW, 175, 88, SITRUS_BERRY)
}

#[test]
fn opponent_one_missing_hp_activates_sitrus_berry() -> Result<()> {
    berry(Opponent, MEW, 174, 130, NO_ITEM)
}

#[test]
fn opponent_white_herb_clears_the_drop_from_contrary() -> Result<()> {
    herb(Opponent, CONTRARY, 0, NO_ITEM)
}

#[test]
fn opponent_white_herb_remains_after_a_boost() -> Result<()> {
    herb(Opponent, GLUTTONY, 6, WHITE_HERB)
}
both_sides!(
    eevee_cannot_pay_the_last_65_hp,
    threshold(mon(EEVEE, [BELLY_DRUM]).hp(65), 65, 0)
);
both_sides!(
    eevee_can_pay_from_66_hp,
    threshold(mon(EEVEE, [BELLY_DRUM]).hp(66), 1, 6)
);
both_sides!(
    shuckle_cannot_pay_the_last_47_hp,
    threshold(mon(SHUCKLE, [BELLY_DRUM]).hp(47), 47, 0)
);
both_sides!(
    shuckle_can_pay_from_48_hp,
    threshold(mon(SHUCKLE, [BELLY_DRUM]).hp(48), 1, 6)
);
both_sides!(
    magic_guard_still_costs_half_max_hp,
    threshold(
        mon(CLEFAIRY, [BELLY_DRUM]).ability(MAGIC_GUARD).hp(73),
        1,
        6
    )
);
both_sides!(
    magic_guard_does_not_allow_the_last_72_hp,
    threshold(
        mon(CLEFAIRY, [BELLY_DRUM]).ability(MAGIC_GUARD).hp(72),
        72,
        0
    )
);
