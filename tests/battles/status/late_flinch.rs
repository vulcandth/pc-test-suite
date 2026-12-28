use super::*;
use ability::{LEVITATE, STENCH};
use item::{KINGS_ROCK, NO_ITEM, RAZOR_FANG};

// A flinch can only prevent an action that has not yet started.
fn late(
    side: Side,
    move_used: Move,
    ability: Ability,
    item: Item,
    attack: Move,
    chance: u8,
) -> Result<()> {
    let user = mon(MEW, [move_used, SWORDS_DANCE]).level(40);
    let other = mon(KOFFING, [attack, SPLASH]).ability(ability).item(item);
    let mut b = battle(side, user, other)?;
    b.accuracy_roll(side, 0)
        .accuracy_roll(side.other(), 0)
        .roll_in(24, 23)
        .roll_in(24, 23)
        .roll_in(100, chance);
    let t = play(&mut b, side, move_used, attack)?;
    assert_eq!(t.first, side);
    assert!(t.after_first.active(side).recharging());
    assert_eq!(t.hits.len(), 2);
    assert!(t.hits[1].damage() > 0);
    // If the menu permits Swords Dance, check the result of that action.
    let actions = b.fight_menu(side)?.actions;
    let action = if actions.contains(&Action::Move(SWORDS_DANCE)) {
        Action::Move(SWORDS_DANCE)
    } else {
        Continue
    };
    let next = play(&mut b, side, action, SPLASH)?;
    assert_eq!(next.after.active(side).stage(Attack), 0);
    assert!(t.after.active(side).recharging());
    assert_eq!(actions, [Continue]);
    next.messages.assert_contains("must recharge!");
    assert!(!next.after.active(side).recharging());
    Ok(())
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_hyper_beam_still_needs_recharge_after_kings_rock_on_9() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, KINGS_ROCK, TACKLE, 9)
}

#[test]
fn player_hyper_beam_still_needs_recharge_after_kings_rock_on_10() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, KINGS_ROCK, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_hyper_beam_still_needs_recharge_after_razor_fang_on_9() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, RAZOR_FANG, TACKLE, 9)
}

#[test]
fn player_hyper_beam_still_needs_recharge_after_razor_fang_on_10() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, RAZOR_FANG, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_hyper_beam_still_needs_recharge_after_stench_on_9() -> Result<()> {
    late(Player, HYPER_BEAM, STENCH, NO_ITEM, TACKLE, 9)
}

#[test]
fn player_hyper_beam_still_needs_recharge_after_stench_on_10() -> Result<()> {
    late(Player, HYPER_BEAM, STENCH, NO_ITEM, TACKLE, 10)
}

#[test]
fn player_hyper_beam_still_needs_recharge_after_headbutt_on_29() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, NO_ITEM, HEADBUTT, 29)
}

#[test]
fn player_hyper_beam_still_needs_recharge_after_headbutt_on_30() -> Result<()> {
    late(Player, HYPER_BEAM, LEVITATE, NO_ITEM, HEADBUTT, 30)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_giga_impact_still_needs_recharge_after_kings_rock_on_9() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, KINGS_ROCK, TACKLE, 9)
}

#[test]
fn player_giga_impact_still_needs_recharge_after_kings_rock_on_10() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, KINGS_ROCK, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_giga_impact_still_needs_recharge_after_razor_fang_on_9() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, RAZOR_FANG, TACKLE, 9)
}

#[test]
fn player_giga_impact_still_needs_recharge_after_razor_fang_on_10() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, RAZOR_FANG, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn player_giga_impact_still_needs_recharge_after_stench_on_9() -> Result<()> {
    late(Player, GIGA_IMPACT, STENCH, NO_ITEM, TACKLE, 9)
}

#[test]
fn player_giga_impact_still_needs_recharge_after_stench_on_10() -> Result<()> {
    late(Player, GIGA_IMPACT, STENCH, NO_ITEM, TACKLE, 10)
}

#[test]
fn player_giga_impact_still_needs_recharge_after_headbutt_on_29() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, NO_ITEM, HEADBUTT, 29)
}

#[test]
fn player_giga_impact_still_needs_recharge_after_headbutt_on_30() -> Result<()> {
    late(Player, GIGA_IMPACT, LEVITATE, NO_ITEM, HEADBUTT, 30)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_hyper_beam_still_needs_recharge_after_kings_rock_on_9() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, KINGS_ROCK, TACKLE, 9)
}

#[test]
fn opponent_hyper_beam_still_needs_recharge_after_kings_rock_on_10() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, KINGS_ROCK, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_hyper_beam_still_needs_recharge_after_razor_fang_on_9() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, RAZOR_FANG, TACKLE, 9)
}

#[test]
fn opponent_hyper_beam_still_needs_recharge_after_razor_fang_on_10() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, RAZOR_FANG, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_hyper_beam_still_needs_recharge_after_stench_on_9() -> Result<()> {
    late(Opponent, HYPER_BEAM, STENCH, NO_ITEM, TACKLE, 9)
}

#[test]
fn opponent_hyper_beam_still_needs_recharge_after_stench_on_10() -> Result<()> {
    late(Opponent, HYPER_BEAM, STENCH, NO_ITEM, TACKLE, 10)
}

#[test]
fn opponent_hyper_beam_still_needs_recharge_after_headbutt_on_29() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, NO_ITEM, HEADBUTT, 29)
}

#[test]
fn opponent_hyper_beam_still_needs_recharge_after_headbutt_on_30() -> Result<()> {
    late(Opponent, HYPER_BEAM, LEVITATE, NO_ITEM, HEADBUTT, 30)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_giga_impact_still_needs_recharge_after_kings_rock_on_9() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, KINGS_ROCK, TACKLE, 9)
}

#[test]
fn opponent_giga_impact_still_needs_recharge_after_kings_rock_on_10() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, KINGS_ROCK, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_giga_impact_still_needs_recharge_after_razor_fang_on_9() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, RAZOR_FANG, TACKLE, 9)
}

#[test]
fn opponent_giga_impact_still_needs_recharge_after_razor_fang_on_10() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, RAZOR_FANG, TACKLE, 10)
}

#[test]
#[ignore = "A late flinch cancels recharge. See docs/regressions.md."]
fn opponent_giga_impact_still_needs_recharge_after_stench_on_9() -> Result<()> {
    late(Opponent, GIGA_IMPACT, STENCH, NO_ITEM, TACKLE, 9)
}

#[test]
fn opponent_giga_impact_still_needs_recharge_after_stench_on_10() -> Result<()> {
    late(Opponent, GIGA_IMPACT, STENCH, NO_ITEM, TACKLE, 10)
}

#[test]
fn opponent_giga_impact_still_needs_recharge_after_headbutt_on_29() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, NO_ITEM, HEADBUTT, 29)
}

#[test]
fn opponent_giga_impact_still_needs_recharge_after_headbutt_on_30() -> Result<()> {
    late(Opponent, GIGA_IMPACT, LEVITATE, NO_ITEM, HEADBUTT, 30)
}
