use item::{CUSTAP_BERRY, LAGGING_TAIL, NO_ITEM, QUICK_CLAW};
use pc_test_suite::prelude::*;

fn quick(held: Item, movement: Move, rolls: &[u8]) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SLOWBRO, [movement])
            .form(form::GALARIAN)
            .ability(ability::QUICK_DRAW)
            .hp(30)
            .item(held),
        mon(JOLTEON, [SPLASH]),
    )?;
    for &roll in rolls {
        b.roll_in(100, roll);
    }
    b.turn(movement, SPLASH)?;
    Ok(b)
}

#[test]
fn quick_draw_succeeds_before_quick_claw() -> Result<()> {
    let b = quick(QUICK_CLAW, TACKLE, &[29])?;
    b.messages().assert_contains("Quick Draw");
    b.messages().assert_absent("Quick Claw");
    Ok(())
}

#[test]
fn quick_claw_can_succeed_after_quick_draw_fails() -> Result<()> {
    let b = quick(QUICK_CLAW, TACKLE, &[30, 19])?;
    b.messages()
        .assert_order(&["Quick Claw", "Slowbro used Tackle", "Jolteon used Splash"]);
    Ok(())
}

#[test]
fn both_quick_effects_can_fail() -> Result<()> {
    let b = quick(QUICK_CLAW, TACKLE, &[30, 20])?;
    b.messages()
        .assert_order(&["Jolteon used Splash", "Slowbro used Tackle"]);
    Ok(())
}

#[test]
fn quick_draw_preserves_the_custap_berry() -> Result<()> {
    let b = quick(CUSTAP_BERRY, TACKLE, &[29])?;
    assert_eq!(b.player().item, CUSTAP_BERRY);
    Ok(())
}

#[test]
fn a_failed_quick_draw_allows_the_custap_berry() -> Result<()> {
    let b = quick(CUSTAP_BERRY, TACKLE, &[30])?;
    assert_eq!(b.player().item, NO_ITEM);
    b.messages()
        .assert_order(&["Custap Berry", "Slowbro used Tackle", "Jolteon used Splash"]);
    Ok(())
}

#[test]
fn quick_draw_ignores_status_moves() -> Result<()> {
    let b = quick(NO_ITEM, SPLASH, &[])?;
    b.messages().assert_absent("Quick Draw");
    b.messages()
        .assert_order(&["Jolteon used Splash", "Slowbro used Splash"]);
    Ok(())
}

#[test]
fn quick_claw_can_activate_for_a_status_move() -> Result<()> {
    let b = quick(QUICK_CLAW, SPLASH, &[19])?;
    b.messages()
        .assert_order(&["Quick Claw", "Slowbro used Splash", "Jolteon used Splash"]);
    Ok(())
}

fn berry(hp: u16, ability: Ability, opponent: Ability, first: Side, item: Item) -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH])
            .ability(ability)
            .hp(hp)
            .item(CUSTAP_BERRY),
        mon(EKANS, [SPLASH]).ability(opponent),
    )?;
    assert_eq!(b.player().max_hp, 235);
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, first);
    assert_eq!(t.after.player.item, item);
    Ok(())
}

#[test]
fn gluttony_uses_custap_at_half_hp() -> Result<()> {
    berry(117, ability::GLUTTONY, ability::SHED_SKIN, Player, NO_ITEM)
}

#[test]
fn gluttony_keeps_custap_above_half_hp() -> Result<()> {
    berry(
        118,
        ability::GLUTTONY,
        ability::SHED_SKIN,
        Opponent,
        CUSTAP_BERRY,
    )
}

#[test]
fn thick_fat_keeps_custap_at_half_hp() -> Result<()> {
    berry(
        117,
        ability::THICK_FAT,
        ability::SHED_SKIN,
        Opponent,
        CUSTAP_BERRY,
    )
}

#[test]
fn thick_fat_uses_custap_at_quarter_hp() -> Result<()> {
    berry(58, ability::THICK_FAT, ability::SHED_SKIN, Player, NO_ITEM)
}

#[test]
fn unnerve_stops_custap_at_quarter_hp() -> Result<()> {
    berry(
        58,
        ability::THICK_FAT,
        ability::UNNERVE,
        Opponent,
        CUSTAP_BERRY,
    )
}

#[test]
fn unnerve_stops_custap_with_gluttony() -> Result<()> {
    berry(
        117,
        ability::GLUTTONY,
        ability::UNNERVE,
        Opponent,
        CUSTAP_BERRY,
    )
}

fn tail(player: Item, opponent: Item, room: bool, attack: Move, first: Side) -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [TRICK_ROOM, attack]).item(player),
        mon(SNORLAX, [SPLASH]).item(opponent),
    )?;
    if room {
        b.turn(TRICK_ROOM, SPLASH)?;
    }
    assert_eq!(b.turn(attack, SPLASH)?.first, first);
    Ok(())
}

#[test]
fn lagging_tail_delays_the_faster_member() -> Result<()> {
    tail(LAGGING_TAIL, NO_ITEM, false, SPLASH, Opponent)
}

#[test]
fn lagging_tail_does_not_cancel_higher_priority() -> Result<()> {
    tail(LAGGING_TAIL, NO_ITEM, false, QUICK_ATTACK, Player)
}

#[test]
fn trick_room_moves_snorlax_first() -> Result<()> {
    tail(NO_ITEM, NO_ITEM, true, SPLASH, Opponent)
}

#[test]
fn lagging_tail_still_delays_snorlax_in_trick_room() -> Result<()> {
    tail(NO_ITEM, LAGGING_TAIL, true, SPLASH, Player)
}

#[test]
fn two_lagging_tails_restore_speed_order() -> Result<()> {
    tail(LAGGING_TAIL, LAGGING_TAIL, false, SPLASH, Player)
}

#[test]
fn two_lagging_tails_respect_trick_room() -> Result<()> {
    tail(LAGGING_TAIL, LAGGING_TAIL, true, SPLASH, Opponent)
}

fn claws(slow: u8, fast: u8, expected: Side) -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [SPLASH]).item(QUICK_CLAW),
        mon(JOLTEON, [SPLASH]).item(QUICK_CLAW),
    )?;
    let t = b
        .roll_in(100, fast)
        .roll_in(100, slow)
        .turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, expected);
    Ok(())
}

#[test]
fn both_claws_activate_and_speed_decides() -> Result<()> {
    claws(19, 19, Opponent)
}

#[test]
fn only_the_slower_claw_activates() -> Result<()> {
    claws(19, 20, Player)
}

#[test]
fn only_the_faster_claw_activates() -> Result<()> {
    claws(20, 19, Opponent)
}

#[test]
fn neither_claw_activates_and_speed_decides() -> Result<()> {
    claws(20, 20, Opponent)
}
