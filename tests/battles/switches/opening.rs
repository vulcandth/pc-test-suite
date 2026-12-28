use super::*;
use crate::support::sides::builder;

fn party(second: Mon) -> [Mon; 3] {
    [
        mon(TENTACOOL, [SPLASH])
            .ability(ability::LIQUID_OOZE)
            .item(item::EJECT_PACK),
        second,
        mon(EEVEE, [SPLASH]),
    ]
}

fn foe() -> Mon {
    mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE)
}

fn select(side: Side, choice: Option<u8>, expected: u8) -> Result<()> {
    let mut plan = builder(side, party(mon(MAGIKARP, [SPLASH])), foe());
    if let Some(slot) = choice {
        plan = plan.send_in(side, slot);
    }
    let mut b = plan.start()?;
    assert_eq!(b.state().active(side).slot, expected);
    assert_eq!(b.party(side, 1)?.item, item::NO_ITEM);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.number, 1);
    assert_eq!(t.before.active(side).slot, expected);
    Ok(())
}

fn fallback(side: Side, hp: u16, expected: u8) -> Result<()> {
    let b = battle(side, party(mon(MAGIKARP, [SPLASH]).hp(hp)), foe())?;
    assert_eq!(b.state().active(side).slot, expected);
    Ok(())
}

fn message(side: Side, ability: Ability, expected: bool) -> Result<()> {
    let lead = mon(TENTACOOL, [SPLASH])
        .ability(ability)
        .item(item::EJECT_PACK);
    let b = battle(side, [lead, mon(EEVEE, [SPLASH])], foe())?;
    assert_eq!(b.messages().contains("Eject Pack activated!"), expected);
    Ok(())
}

#[test]
fn player_the_first_live_reserve_enters_by_default() -> Result<()> {
    select(Player, None, 2)
}

#[test]
fn player_the_selected_third_member_starts_turn_one() -> Result<()> {
    select(Player, Some(3), 3)
}

#[test]
fn player_the_selected_second_member_starts_turn_one() -> Result<()> {
    select(Player, Some(2), 2)
}

#[test]
fn player_a_fainted_reserve_cannot_enter() -> Result<()> {
    fallback(Player, 0, 3)
}

#[test]
fn player_a_reserve_with_one_hp_can_enter() -> Result<()> {
    fallback(Player, 1, 2)
}

#[test]
fn player_intimidate_announces_eject_pack_before_turn_one() -> Result<()> {
    message(Player, ability::LIQUID_OOZE, true)
}

#[test]
fn player_clear_body_prevents_the_eject_pack_message() -> Result<()> {
    message(Player, ability::CLEAR_BODY, false)
}

#[test]
fn opponent_the_first_live_reserve_enters_by_default() -> Result<()> {
    select(Opponent, None, 2)
}

#[test]
fn opponent_the_selected_third_member_starts_turn_one() -> Result<()> {
    select(Opponent, Some(3), 3)
}

#[test]
fn opponent_the_selected_second_member_starts_turn_one() -> Result<()> {
    select(Opponent, Some(2), 2)
}

#[test]
fn opponent_a_fainted_reserve_cannot_enter() -> Result<()> {
    fallback(Opponent, 0, 3)
}

#[test]
fn opponent_a_reserve_with_one_hp_can_enter() -> Result<()> {
    fallback(Opponent, 1, 2)
}

#[test]
fn opponent_intimidate_announces_eject_pack_before_turn_one() -> Result<()> {
    message(Opponent, ability::LIQUID_OOZE, true)
}

#[test]
fn opponent_clear_body_prevents_the_eject_pack_message() -> Result<()> {
    message(Opponent, ability::CLEAR_BODY, false)
}
