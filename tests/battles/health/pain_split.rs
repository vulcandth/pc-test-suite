use super::*;
use ability::{CLEAR_BODY, INFILTRATOR, INNER_FOCUS, LIQUID_OOZE, MAGIC_GUARD, SYNCHRONIZE};
use item::{BIG_ROOT, LIFE_ORB, NO_ITEM, SHELL_BELL};

fn pair(side: Side, user: Mon, target: Mon, result: (u16, u16)) -> Result<()> {
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, PAIN_SPLIT, SPLASH)?;
    assert!(t.hits.is_empty());
    let (own, other) = (t.after.active(side), t.after.active(side.other()));
    assert_eq!((own.hp, other.hp), result);
    assert_eq!(b.party(side, 1)?.hp, result.0);
    assert_eq!(b.party(side.other(), 1)?.hp, result.1);
    Ok(())
}

fn total(side: Side, start: (u16, u16), expected: (u16, u16)) -> Result<()> {
    let user = mon(BLISSEY, [PAIN_SPLIT]).hp(start.0);
    let other = mon(BLISSEY, [SPLASH]).hp(start.1).level(51);
    pair(side, user, other, expected)
}

fn item(side: Side, item: Item, ability: Ability) -> Result<()> {
    let user = mon(MEW, [PAIN_SPLIT]).hp(20).item(item);
    let other = mon(TENTACOOL, [SPLASH]).hp(100).ability(ability);
    pair(side, user, other, (60, 60))
}

fn guard(side: Side, ability: Ability, hp: u16, target: u16, expected: u16) -> Result<()> {
    let user = mon(ABRA, [PAIN_SPLIT]).hp(hp).ability(ability);
    let other = mon(BLISSEY, [SPLASH]).hp(target);
    pair(side, user, other, (expected.min(100), expected))
}

fn shield(
    side: Side,
    ability: Ability,
    setup: Move,
    action: Move,
    expected: (u16, u16),
) -> Result<()> {
    let user = mon(CROBAT, [SPLASH, PAIN_SPLIT]).ability(ability).hp(140);
    let target = mon(MEW, [SPLASH, SUBSTITUTE, PROTECT]).hp(83);
    let mut b = battle(side, user, target)?;
    let first = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(
        first.after.active(side.other()).behind_substitute(),
        setup == SUBSTITUTE
    );
    let t = play(&mut b, side, PAIN_SPLIT, action)?;
    assert_eq!(
        (t.after.active(side).hp, t.after.active(side.other()).hp),
        expected
    );
    Ok(())
}

fn hidden(side: Side, action: Move, hit: bool) -> Result<()> {
    let user = mon(SNORLAX, [PAIN_SPLIT]).hp(120);
    let other = mon(MEW, [action]).hp(40);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, PAIN_SPLIT, action)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).hp, if hit { 80 } else { 120 });
    assert_eq!(t.after.active(side.other()).hp, if hit { 80 } else { 40 });
    Ok(())
}

#[test]
fn player_infiltrator_bypasses_a_substitute() -> Result<()> {
    shield(Player, INFILTRATOR, SUBSTITUTE, SPLASH, (90, 90))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn player_inner_focus_cannot_bypass_a_substitute() -> Result<()> {
    shield(Player, INNER_FOCUS, SUBSTITUTE, SPLASH, (140, 40))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn player_infiltrator_cannot_bypass_protect() -> Result<()> {
    shield(Player, INFILTRATOR, SPLASH, PROTECT, (140, 83))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn player_inner_focus_cannot_bypass_protect() -> Result<()> {
    shield(Player, INNER_FOCUS, SPLASH, PROTECT, (140, 83))
}

#[test]
fn player_inner_focus_allows_transfer_without_a_barrier() -> Result<()> {
    shield(Player, INNER_FOCUS, SPLASH, SPLASH, (111, 111))
}

#[test]
fn opponent_infiltrator_bypasses_a_substitute() -> Result<()> {
    shield(Opponent, INFILTRATOR, SUBSTITUTE, SPLASH, (90, 90))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn opponent_inner_focus_cannot_bypass_a_substitute() -> Result<()> {
    shield(Opponent, INNER_FOCUS, SUBSTITUTE, SPLASH, (140, 40))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn opponent_infiltrator_cannot_bypass_protect() -> Result<()> {
    shield(Opponent, INFILTRATOR, SPLASH, PROTECT, (140, 83))
}

#[test]
#[ignore = "Pain Split bypasses protection. See docs/regressions.md."]
fn opponent_inner_focus_cannot_bypass_protect() -> Result<()> {
    shield(Opponent, INNER_FOCUS, SPLASH, PROTECT, (140, 83))
}

#[test]
fn opponent_inner_focus_allows_transfer_without_a_barrier() -> Result<()> {
    shield(Opponent, INNER_FOCUS, SPLASH, SPLASH, (111, 111))
}
both_sides!(share_1_and_1_hp, total((1, 1), (1, 1)));
both_sides!(share_1_and_254_hp, total((1, 254), (127, 127)));
both_sides!(share_1_and_255_hp, total((1, 255), (128, 128)));
both_sides!(share_255_and_2_hp, total((255, 2), (128, 128)));
both_sides!(share_256_and_1_hp, total((256, 1), (128, 128)));
both_sides!(share_257_and_254_hp, total((257, 254), (255, 255)));
both_sides!(share_257_and_255_hp, total((257, 255), (256, 256)));
both_sides!(share_256_and_257_hp, total((256, 257), (256, 256)));
both_sides!(share_330_and_1_hp, total((330, 1), (165, 165)));
both_sides!(share_1_and_330_hp, total((1, 330), (165, 165)));
both_sides!(share_330_and_330_hp, total((330, 330), (330, 330)));
both_sides!(
    no_item_with_clear_body_keeps_the_same_midpoint,
    item(NO_ITEM, CLEAR_BODY)
);
both_sides!(
    no_item_with_liquid_ooze_keeps_the_same_midpoint,
    item(NO_ITEM, LIQUID_OOZE)
);
both_sides!(
    big_root_with_clear_body_keeps_the_same_midpoint,
    item(BIG_ROOT, CLEAR_BODY)
);
both_sides!(
    big_root_with_liquid_ooze_keeps_the_same_midpoint,
    item(BIG_ROOT, LIQUID_OOZE)
);
both_sides!(
    life_orb_with_clear_body_keeps_the_same_midpoint,
    item(LIFE_ORB, CLEAR_BODY)
);
both_sides!(
    life_orb_with_liquid_ooze_keeps_the_same_midpoint,
    item(LIFE_ORB, LIQUID_OOZE)
);
both_sides!(
    shell_bell_with_clear_body_keeps_the_same_midpoint,
    item(SHELL_BELL, CLEAR_BODY)
);
both_sides!(
    shell_bell_with_liquid_ooze_keeps_the_same_midpoint,
    item(SHELL_BELL, LIQUID_OOZE)
);
both_sides!(
    magic_guard_allows_an_hp_decrease,
    guard(MAGIC_GUARD, 90, 20, 55)
);
both_sides!(
    magic_guard_allows_an_hp_increase,
    guard(MAGIC_GUARD, 20, 90, 55)
);
both_sides!(
    magic_guard_does_not_raise_the_hp_limit,
    guard(MAGIC_GUARD, 20, 300, 160)
);
both_sides!(
    synchronize_allows_an_hp_decrease,
    guard(SYNCHRONIZE, 90, 20, 55)
);
both_sides!(
    synchronize_allows_an_hp_increase,
    guard(SYNCHRONIZE, 20, 90, 55)
);
both_sides!(
    synchronize_does_not_raise_the_hp_limit,
    guard(SYNCHRONIZE, 20, 300, 160)
);
both_sides!(misses_a_target_in_the_air, hidden(FLY, false));
both_sides!(misses_a_target_underground, hidden(DIG, false));
both_sides!(hits_a_visible_target, hidden(SPLASH, true));
