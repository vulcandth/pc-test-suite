use super::*;
use crate::support::sides::builder;
use ability::{SNIPER, SUCTION_CUPS};
use item::{EJECT_BUTTON, LIFE_ORB, NO_ITEM, RED_CARD, SHELL_BELL};

fn hit(side: Side, movement: Move, held: Item, ability: Ability, own_item: Item) -> Result<Battle> {
    let user = mon(OCTILLERY, [movement])
        .ability(ability)
        .item(own_item)
        .hp(75);
    let target = mon(SNORLAX, [SPLASH]).item(held);
    let mut b = battle(
        side,
        [user, mon(EEVEE, [SPLASH])],
        [target, mon(MAGIKARP, [SPLASH])],
    )?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert!(t.hits[0].damage() > 0 && t.hits[0].hp_after > 0);
    Ok(b)
}

// These tests use the rule from Generation VII for the Eject Button.
fn pivot(side: Side, movement: Move, held: Item, attacker: u8, holder: u8) -> Result<()> {
    let b = hit(side, movement, held, SNIPER, NO_ITEM)?;
    assert_eq!(b.state().active(side).slot, attacker);
    assert_eq!(b.state().active(side.other()).slot, holder);
    Ok(())
}

fn spent(side: Side, movement: Move, held: Item, expected: Item) -> Result<()> {
    let b = hit(side, movement, held, SNIPER, NO_ITEM)?;
    assert_eq!(b.party(side.other(), 1)?.item, expected);
    Ok(())
}

fn miss(side: Side, movement: Move, held: Item) -> Result<()> {
    let user = [
        mon(OCTILLERY, [movement]).ability(SNIPER),
        mon(EEVEE, [SPLASH]),
    ];
    let target = [mon(SNORLAX, [SPLASH]).item(held), mon(MAGIKARP, [SPLASH])];
    let mut b = builder(side, user, target)
        .stage(side, Accuracy, -6)
        .start()?;
    b.accuracy_roll(side, 99);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).slot, 1);
    assert_eq!(t.after.active(side.other()).slot, 1);
    assert_eq!(t.after.active(side.other()).item, held);
    Ok(())
}

fn suction(side: Side, held: Item, ability: Ability, slot: u8) -> Result<()> {
    let b = hit(side, TACKLE, held, ability, NO_ITEM)?;
    assert_eq!(b.party(side.other(), 1)?.item, NO_ITEM);
    let switched = if held == RED_CARD { side } else { side.other() };
    assert_eq!(b.state().active(switched).slot, slot);
    Ok(())
}

fn timing(side: Side, held: Item, own_item: Item, change: bool) -> Result<()> {
    let b = hit(side, TACKLE, held, SNIPER, own_item)?;
    assert_eq!(
        b.state().active(side).slot,
        if held == RED_CARD { 2 } else { 1 }
    );
    let old = b.party(side, 1)?;
    let holder = b.party(side.other(), 1)?;
    let expected = match (own_item, change) {
        (_, false) => 75,
        (LIFE_ORB, true) => 75 - old.max_hp / 10,
        (SHELL_BELL, true) => 75 + (holder.max_hp - holder.hp) / 8,
        _ => unreachable!(),
    };
    assert_eq!(old.hp, expected);
    Ok(())
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_keeps_the_u_turn_user_in_battle() -> Result<()> {
    pivot(Player, U_TURN, EJECT_BUTTON, 1, 2)
}

#[test]
fn player_u_turn_replaces_the_attacker_without_an_item() -> Result<()> {
    pivot(Player, U_TURN, NO_ITEM, 2, 1)
}

#[test]
fn player_u_turn_still_replaces_the_attacker_against_red_card() -> Result<()> {
    pivot(Player, U_TURN, RED_CARD, 2, 1)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_is_consumed_after_u_turn() -> Result<()> {
    spent(Player, U_TURN, EJECT_BUTTON, NO_ITEM)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn player_red_card_is_consumed_after_u_turn() -> Result<()> {
    spent(Player, U_TURN, RED_CARD, NO_ITEM)
}

#[test]
fn player_a_miss_keeps_the_eject_button_against_u_turn() -> Result<()> {
    miss(Player, U_TURN, EJECT_BUTTON)
}

#[test]
fn player_a_miss_keeps_the_red_card_against_u_turn() -> Result<()> {
    miss(Player, U_TURN, RED_CARD)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_keeps_the_volt_switch_user_in_battle() -> Result<()> {
    pivot(Player, VOLT_SWITCH, EJECT_BUTTON, 1, 2)
}

#[test]
fn player_volt_switch_replaces_the_attacker_without_an_item() -> Result<()> {
    pivot(Player, VOLT_SWITCH, NO_ITEM, 2, 1)
}

#[test]
fn player_volt_switch_still_replaces_the_attacker_against_red_card() -> Result<()> {
    pivot(Player, VOLT_SWITCH, RED_CARD, 2, 1)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_is_consumed_after_volt_switch() -> Result<()> {
    spent(Player, VOLT_SWITCH, EJECT_BUTTON, NO_ITEM)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn player_red_card_is_consumed_after_volt_switch() -> Result<()> {
    spent(Player, VOLT_SWITCH, RED_CARD, NO_ITEM)
}

#[test]
fn player_a_miss_keeps_the_eject_button_against_volt_switch() -> Result<()> {
    miss(Player, VOLT_SWITCH, EJECT_BUTTON)
}

#[test]
fn player_a_miss_keeps_the_red_card_against_volt_switch() -> Result<()> {
    miss(Player, VOLT_SWITCH, RED_CARD)
}

#[test]
fn player_suction_cups_stops_red_card_after_consumption() -> Result<()> {
    suction(Player, RED_CARD, SUCTION_CUPS, 1)
}

#[test]
fn player_red_card_replaces_a_sniper_attacker() -> Result<()> {
    suction(Player, RED_CARD, SNIPER, 2)
}

#[test]
#[ignore = "The attacker's Suction Cups stops the Eject Button. See docs/regressions.md."]
fn player_the_attackers_suction_cups_cannot_block_eject_button() -> Result<()> {
    suction(Player, EJECT_BUTTON, SUCTION_CUPS, 2)
}

#[test]
fn player_a_sniper_hit_activates_eject_button() -> Result<()> {
    suction(Player, EJECT_BUTTON, SNIPER, 2)
}

#[test]
#[ignore = "The attacker uses its item before the Red Card. See docs/regressions.md."]
fn player_red_card_prevents_life_orb_damage() -> Result<()> {
    timing(Player, RED_CARD, LIFE_ORB, false)
}

#[test]
fn player_life_orb_deals_damage_without_red_card() -> Result<()> {
    timing(Player, NO_ITEM, LIFE_ORB, true)
}

#[test]
#[ignore = "The attacker uses its item before the Red Card. See docs/regressions.md."]
fn player_red_card_prevents_shell_bell_recovery() -> Result<()> {
    timing(Player, RED_CARD, SHELL_BELL, false)
}

#[test]
fn player_shell_bell_heals_without_red_card() -> Result<()> {
    timing(Player, NO_ITEM, SHELL_BELL, true)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_keeps_the_u_turn_user_in_battle() -> Result<()> {
    pivot(Opponent, U_TURN, EJECT_BUTTON, 1, 2)
}

#[test]
fn opponent_u_turn_replaces_the_attacker_without_an_item() -> Result<()> {
    pivot(Opponent, U_TURN, NO_ITEM, 2, 1)
}

#[test]
fn opponent_u_turn_still_replaces_the_attacker_against_red_card() -> Result<()> {
    pivot(Opponent, U_TURN, RED_CARD, 2, 1)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_is_consumed_after_u_turn() -> Result<()> {
    spent(Opponent, U_TURN, EJECT_BUTTON, NO_ITEM)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn opponent_red_card_is_consumed_after_u_turn() -> Result<()> {
    spent(Opponent, U_TURN, RED_CARD, NO_ITEM)
}

#[test]
fn opponent_a_miss_keeps_the_eject_button_against_u_turn() -> Result<()> {
    miss(Opponent, U_TURN, EJECT_BUTTON)
}

#[test]
fn opponent_a_miss_keeps_the_red_card_against_u_turn() -> Result<()> {
    miss(Opponent, U_TURN, RED_CARD)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_keeps_the_volt_switch_user_in_battle() -> Result<()> {
    pivot(Opponent, VOLT_SWITCH, EJECT_BUTTON, 1, 2)
}

#[test]
fn opponent_volt_switch_replaces_the_attacker_without_an_item() -> Result<()> {
    pivot(Opponent, VOLT_SWITCH, NO_ITEM, 2, 1)
}

#[test]
fn opponent_volt_switch_still_replaces_the_attacker_against_red_card() -> Result<()> {
    pivot(Opponent, VOLT_SWITCH, RED_CARD, 2, 1)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_is_consumed_after_volt_switch() -> Result<()> {
    spent(Opponent, VOLT_SWITCH, EJECT_BUTTON, NO_ITEM)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn opponent_red_card_is_consumed_after_volt_switch() -> Result<()> {
    spent(Opponent, VOLT_SWITCH, RED_CARD, NO_ITEM)
}

#[test]
fn opponent_a_miss_keeps_the_eject_button_against_volt_switch() -> Result<()> {
    miss(Opponent, VOLT_SWITCH, EJECT_BUTTON)
}

#[test]
fn opponent_a_miss_keeps_the_red_card_against_volt_switch() -> Result<()> {
    miss(Opponent, VOLT_SWITCH, RED_CARD)
}

#[test]
fn opponent_suction_cups_stops_red_card_after_consumption() -> Result<()> {
    suction(Opponent, RED_CARD, SUCTION_CUPS, 1)
}

#[test]
fn opponent_red_card_replaces_a_sniper_attacker() -> Result<()> {
    suction(Opponent, RED_CARD, SNIPER, 2)
}

#[test]
#[ignore = "The attacker's Suction Cups stops the Eject Button. See docs/regressions.md."]
fn opponent_the_attackers_suction_cups_cannot_block_eject_button() -> Result<()> {
    suction(Opponent, EJECT_BUTTON, SUCTION_CUPS, 2)
}

#[test]
fn opponent_a_sniper_hit_activates_eject_button() -> Result<()> {
    suction(Opponent, EJECT_BUTTON, SNIPER, 2)
}

#[test]
#[ignore = "The attacker uses its item before the Red Card. See docs/regressions.md."]
fn opponent_red_card_prevents_life_orb_damage() -> Result<()> {
    timing(Opponent, RED_CARD, LIFE_ORB, false)
}

#[test]
fn opponent_life_orb_deals_damage_without_red_card() -> Result<()> {
    timing(Opponent, NO_ITEM, LIFE_ORB, true)
}

#[test]
#[ignore = "The attacker uses its item before the Red Card. See docs/regressions.md."]
fn opponent_red_card_prevents_shell_bell_recovery() -> Result<()> {
    timing(Opponent, RED_CARD, SHELL_BELL, false)
}

#[test]
fn opponent_shell_bell_heals_without_red_card() -> Result<()> {
    timing(Opponent, NO_ITEM, SHELL_BELL, true)
}

fn forced_message(side: Side, movement: Move, held: Item, expected: bool) -> Result<()> {
    let b = hit(side, movement, held, SNIPER, NO_ITEM)?;
    assert_eq!(b.messages().contains("was dragged out!"), expected);
    Ok(())
}

fn button_target(side: Side, movement: Move, held: Item, expected: u8) -> Result<()> {
    let b = hit(side, movement, held, SNIPER, NO_ITEM)?;
    assert_eq!(b.state().active(side.other()).slot, expected);
    Ok(())
}

#[test]
fn player_red_card_announces_the_forced_switch_after_tackle() -> Result<()> {
    forced_message(Player, TACKLE, RED_CARD, true)
}

#[test]
fn player_eject_button_replaces_the_target_after_tackle() -> Result<()> {
    button_target(Player, TACKLE, EJECT_BUTTON, 2)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn player_red_card_announces_the_forced_switch_after_u_turn() -> Result<()> {
    forced_message(Player, U_TURN, RED_CARD, true)
}

#[test]
fn player_u_turn_does_not_force_a_switch_without_red_card() -> Result<()> {
    forced_message(Player, U_TURN, NO_ITEM, false)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_replaces_the_target_after_u_turn() -> Result<()> {
    button_target(Player, U_TURN, EJECT_BUTTON, 2)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn player_red_card_announces_the_forced_switch_after_volt_switch() -> Result<()> {
    forced_message(Player, VOLT_SWITCH, RED_CARD, true)
}

#[test]
fn player_volt_switch_does_not_force_a_switch_without_red_card() -> Result<()> {
    forced_message(Player, VOLT_SWITCH, NO_ITEM, false)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn player_eject_button_replaces_the_target_after_volt_switch() -> Result<()> {
    button_target(Player, VOLT_SWITCH, EJECT_BUTTON, 2)
}

#[test]
fn opponent_red_card_announces_the_forced_switch_after_tackle() -> Result<()> {
    forced_message(Opponent, TACKLE, RED_CARD, true)
}

#[test]
fn opponent_eject_button_replaces_the_target_after_tackle() -> Result<()> {
    button_target(Opponent, TACKLE, EJECT_BUTTON, 2)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn opponent_red_card_announces_the_forced_switch_after_u_turn() -> Result<()> {
    forced_message(Opponent, U_TURN, RED_CARD, true)
}

#[test]
fn opponent_u_turn_does_not_force_a_switch_without_red_card() -> Result<()> {
    forced_message(Opponent, U_TURN, NO_ITEM, false)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_replaces_the_target_after_u_turn() -> Result<()> {
    button_target(Opponent, U_TURN, EJECT_BUTTON, 2)
}

#[test]
#[ignore = "The attack takes priority over the Red Card. See docs/regressions.md."]
fn opponent_red_card_announces_the_forced_switch_after_volt_switch() -> Result<()> {
    forced_message(Opponent, VOLT_SWITCH, RED_CARD, true)
}

#[test]
fn opponent_volt_switch_does_not_force_a_switch_without_red_card() -> Result<()> {
    forced_message(Opponent, VOLT_SWITCH, NO_ITEM, false)
}

#[test]
#[ignore = "The attack takes priority over the Eject Button. See docs/regressions.md."]
fn opponent_eject_button_replaces_the_target_after_volt_switch() -> Result<()> {
    button_target(Opponent, VOLT_SWITCH, EJECT_BUTTON, 2)
}
