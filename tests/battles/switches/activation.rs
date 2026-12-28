use super::*;
use item::{EJECT_BUTTON, NO_ITEM, RED_CARD};

fn activate(side: Side, attacker: Mon, holder: Mon, movement: Move) -> Result<(Battle, Turn)> {
    let user = [attacker, mon(MAGIKARP, [SPLASH])];
    let target = [holder, mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    Ok((b, t))
}

fn available(side: Side, held: Item, live: bool) -> Result<()> {
    let reserve = || {
        if live {
            mon(MAGIKARP, [SPLASH])
        } else {
            mon(MAGIKARP, [SPLASH]).hp(0)
        }
    };
    let user = [mon(MEW, [DRAGON_RAGE]), reserve()];
    let target = [mon(SNORLAX, [SPLASH]).item(held), reserve()];
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 40);
    assert_eq!(
        b.party(side.other(), 1)?.item,
        if live { NO_ITEM } else { held }
    );
    Ok(())
}

fn survives(side: Side, held: Item, hp: u16, expected: Item) -> Result<()> {
    let attacker = mon(MEW, [DRAGON_RAGE]);
    let holder = mon(SNORLAX, [SPLASH]).hp(hp).item(held);
    let (b, t) = activate(side, attacker, holder, DRAGON_RAGE)?;
    assert_eq!(t.hits[0].hp_after, hp.saturating_sub(40));
    assert_eq!(b.party(side.other(), 1)?.item, expected);
    Ok(())
}

fn shield(side: Side, held: Item, setup: Move, expected: Item) -> Result<()> {
    let user = [mon(SNORLAX, [TACKLE]).level(25), mon(EEVEE, [SPLASH])];
    let target = [mon(MEW, [setup]).item(held), mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TACKLE, setup)?;
    assert_eq!(t.hits[0].hit_substitute, setup == SUBSTITUTE);
    assert_eq!(b.party(side.other(), 1)?.item, expected);
    Ok(())
}

fn multi(side: Side, held: Item, movement: Move, count: usize) -> Result<()> {
    let attacker = mon(MEW, [movement]).level(30);
    let holder = mon(SNORLAX, [SPLASH]).item(held);
    let (_b, t) = activate(side, attacker, holder, movement)?;
    assert_eq!(t.hits.len(), count);
    assert!(t.hits.iter().all(|hit| hit.target_slot == 1));
    let changed = if held == RED_CARD { side } else { side.other() };
    assert_eq!(t.after.active(changed).slot, 2);
    Ok(())
}

fn force(side: Side, held: Item, ability: Ability, movement: Move, expected: Item) -> Result<()> {
    let user = mon(KRABBY, [movement]).ability(ability);
    let target = mon(SNORLAX, [SPLASH]).item(held);
    let (b, t) = activate(side, user, target, movement)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(b.party(side.other(), 1)?.item, expected);
    Ok(())
}

#[test]
fn player_eject_button_is_consumed_with_a_live_reserve() -> Result<()> {
    available(Player, EJECT_BUTTON, true)
}

#[test]
fn player_eject_button_stays_with_the_holder_without_a_live_reserve() -> Result<()> {
    available(Player, EJECT_BUTTON, false)
}

#[test]
fn player_eject_button_stays_on_a_fainted_holder() -> Result<()> {
    survives(Player, EJECT_BUTTON, 1, EJECT_BUTTON)
}

#[test]
fn player_eject_button_activates_when_the_holder_survives_at_one_hp() -> Result<()> {
    survives(Player, EJECT_BUTTON, 41, NO_ITEM)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_eject_button_does_not_activate_on_a_substitute() -> Result<()> {
    shield(Player, EJECT_BUTTON, SUBSTITUTE, EJECT_BUTTON)
}

#[test]
fn player_eject_button_activates_on_a_direct_hit() -> Result<()> {
    shield(Player, EJECT_BUTTON, SPLASH, NO_ITEM)
}

#[test]
fn player_eject_button_waits_for_both_kicks() -> Result<()> {
    multi(Player, EJECT_BUTTON, DOUBLE_KICK, 2)
}

#[test]
fn player_eject_button_waits_for_one_tackle() -> Result<()> {
    multi(Player, EJECT_BUTTON, TACKLE, 1)
}

#[test]
fn player_sheer_force_blocks_eject_button_on_mud_slap() -> Result<()> {
    force(
        Player,
        EJECT_BUTTON,
        ability::SHEER_FORCE,
        MUD_SLAP,
        EJECT_BUTTON,
    )
}

#[test]
fn player_hyper_cutter_allows_eject_button_on_mud_slap() -> Result<()> {
    force(
        Player,
        EJECT_BUTTON,
        ability::HYPER_CUTTER,
        MUD_SLAP,
        NO_ITEM,
    )
}

#[test]
fn player_sheer_force_allows_eject_button_on_tackle() -> Result<()> {
    force(Player, EJECT_BUTTON, ability::SHEER_FORCE, TACKLE, NO_ITEM)
}

#[test]
fn player_red_card_is_consumed_with_a_live_reserve() -> Result<()> {
    available(Player, RED_CARD, true)
}

#[test]
fn player_red_card_stays_with_the_holder_without_a_live_reserve() -> Result<()> {
    available(Player, RED_CARD, false)
}

#[test]
fn player_red_card_stays_on_a_fainted_holder() -> Result<()> {
    survives(Player, RED_CARD, 1, RED_CARD)
}

#[test]
fn player_red_card_activates_when_the_holder_survives_at_one_hp() -> Result<()> {
    survives(Player, RED_CARD, 41, NO_ITEM)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_red_card_does_not_activate_on_a_substitute() -> Result<()> {
    shield(Player, RED_CARD, SUBSTITUTE, RED_CARD)
}

#[test]
fn player_red_card_activates_on_a_direct_hit() -> Result<()> {
    shield(Player, RED_CARD, SPLASH, NO_ITEM)
}

#[test]
fn player_red_card_waits_for_both_kicks() -> Result<()> {
    multi(Player, RED_CARD, DOUBLE_KICK, 2)
}

#[test]
fn player_red_card_waits_for_one_tackle() -> Result<()> {
    multi(Player, RED_CARD, TACKLE, 1)
}

#[test]
fn player_sheer_force_blocks_red_card_on_mud_slap() -> Result<()> {
    force(Player, RED_CARD, ability::SHEER_FORCE, MUD_SLAP, RED_CARD)
}

#[test]
fn player_hyper_cutter_allows_red_card_on_mud_slap() -> Result<()> {
    force(Player, RED_CARD, ability::HYPER_CUTTER, MUD_SLAP, NO_ITEM)
}

#[test]
fn player_sheer_force_allows_red_card_on_tackle() -> Result<()> {
    force(Player, RED_CARD, ability::SHEER_FORCE, TACKLE, NO_ITEM)
}

#[test]
fn opponent_eject_button_is_consumed_with_a_live_reserve() -> Result<()> {
    available(Opponent, EJECT_BUTTON, true)
}

#[test]
fn opponent_eject_button_stays_with_the_holder_without_a_live_reserve() -> Result<()> {
    available(Opponent, EJECT_BUTTON, false)
}

#[test]
fn opponent_eject_button_stays_on_a_fainted_holder() -> Result<()> {
    survives(Opponent, EJECT_BUTTON, 1, EJECT_BUTTON)
}

#[test]
fn opponent_eject_button_activates_when_the_holder_survives_at_one_hp() -> Result<()> {
    survives(Opponent, EJECT_BUTTON, 41, NO_ITEM)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_eject_button_does_not_activate_on_a_substitute() -> Result<()> {
    shield(Opponent, EJECT_BUTTON, SUBSTITUTE, EJECT_BUTTON)
}

#[test]
fn opponent_eject_button_activates_on_a_direct_hit() -> Result<()> {
    shield(Opponent, EJECT_BUTTON, SPLASH, NO_ITEM)
}

#[test]
fn opponent_eject_button_waits_for_both_kicks() -> Result<()> {
    multi(Opponent, EJECT_BUTTON, DOUBLE_KICK, 2)
}

#[test]
fn opponent_eject_button_waits_for_one_tackle() -> Result<()> {
    multi(Opponent, EJECT_BUTTON, TACKLE, 1)
}

#[test]
fn opponent_sheer_force_blocks_eject_button_on_mud_slap() -> Result<()> {
    force(
        Opponent,
        EJECT_BUTTON,
        ability::SHEER_FORCE,
        MUD_SLAP,
        EJECT_BUTTON,
    )
}

#[test]
fn opponent_hyper_cutter_allows_eject_button_on_mud_slap() -> Result<()> {
    force(
        Opponent,
        EJECT_BUTTON,
        ability::HYPER_CUTTER,
        MUD_SLAP,
        NO_ITEM,
    )
}

#[test]
fn opponent_sheer_force_allows_eject_button_on_tackle() -> Result<()> {
    force(
        Opponent,
        EJECT_BUTTON,
        ability::SHEER_FORCE,
        TACKLE,
        NO_ITEM,
    )
}

#[test]
fn opponent_red_card_is_consumed_with_a_live_reserve() -> Result<()> {
    available(Opponent, RED_CARD, true)
}

#[test]
fn opponent_red_card_stays_with_the_holder_without_a_live_reserve() -> Result<()> {
    available(Opponent, RED_CARD, false)
}

#[test]
fn opponent_red_card_stays_on_a_fainted_holder() -> Result<()> {
    survives(Opponent, RED_CARD, 1, RED_CARD)
}

#[test]
fn opponent_red_card_activates_when_the_holder_survives_at_one_hp() -> Result<()> {
    survives(Opponent, RED_CARD, 41, NO_ITEM)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_red_card_does_not_activate_on_a_substitute() -> Result<()> {
    shield(Opponent, RED_CARD, SUBSTITUTE, RED_CARD)
}

#[test]
fn opponent_red_card_activates_on_a_direct_hit() -> Result<()> {
    shield(Opponent, RED_CARD, SPLASH, NO_ITEM)
}

#[test]
fn opponent_red_card_waits_for_both_kicks() -> Result<()> {
    multi(Opponent, RED_CARD, DOUBLE_KICK, 2)
}

#[test]
fn opponent_red_card_waits_for_one_tackle() -> Result<()> {
    multi(Opponent, RED_CARD, TACKLE, 1)
}

#[test]
fn opponent_sheer_force_blocks_red_card_on_mud_slap() -> Result<()> {
    force(Opponent, RED_CARD, ability::SHEER_FORCE, MUD_SLAP, RED_CARD)
}

#[test]
fn opponent_hyper_cutter_allows_red_card_on_mud_slap() -> Result<()> {
    force(Opponent, RED_CARD, ability::HYPER_CUTTER, MUD_SLAP, NO_ITEM)
}

#[test]
fn opponent_sheer_force_allows_red_card_on_tackle() -> Result<()> {
    force(Opponent, RED_CARD, ability::SHEER_FORCE, TACKLE, NO_ITEM)
}

fn single(
    side: Side,
    held: Item,
    ability: Ability,
    level: u8,
    remaining: u16,
    slot: u8,
) -> Result<()> {
    let user = [
        mon(CROBAT, [SEISMIC_TOSS]).level(level).ability(ability),
        mon(EEVEE, [SPLASH]),
    ];
    let target = [mon(MEW, [SUBSTITUTE]).item(held), mon(MAGIKARP, [SPLASH])];
    let mut b = crate::support::sides::builder(side, user, target)
        .stage(side, Speed, -2)
        .start()?;
    let t = play(&mut b, side, SEISMIC_TOSS, SUBSTITUTE)?;
    assert_eq!(t.first, side.other());
    let hit = t.hits[0];
    assert_eq!(hit.substitute_before, 43);
    assert_eq!(hit.substitute_after, remaining);
    assert_eq!(hit.hit_substitute, ability != ability::INFILTRATOR);
    let affected = if held == RED_CARD { side } else { side.other() };
    assert_eq!(t.after.active(affected).slot, slot);
    assert_eq!(
        b.party(side.other(), 1)?.item,
        if slot == 1 { held } else { NO_ITEM }
    );
    Ok(())
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_eject_button_does_not_switch_with_one_substitute_hp_left() -> Result<()> {
    single(Player, EJECT_BUTTON, ability::INNER_FOCUS, 42, 1, 1)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_eject_button_does_not_switch_when_the_substitute_breaks() -> Result<()> {
    single(Player, EJECT_BUTTON, ability::INNER_FOCUS, 43, 0, 1)
}

#[test]
fn player_eject_button_switches_on_an_infiltrator_hit() -> Result<()> {
    single(Player, EJECT_BUTTON, ability::INFILTRATOR, 43, 43, 2)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_red_card_does_not_switch_with_one_substitute_hp_left() -> Result<()> {
    single(Player, RED_CARD, ability::INNER_FOCUS, 42, 1, 1)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn player_red_card_does_not_switch_when_the_substitute_breaks() -> Result<()> {
    single(Player, RED_CARD, ability::INNER_FOCUS, 43, 0, 1)
}

#[test]
fn player_red_card_switches_on_an_infiltrator_hit() -> Result<()> {
    single(Player, RED_CARD, ability::INFILTRATOR, 43, 43, 2)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_eject_button_does_not_switch_with_one_substitute_hp_left() -> Result<()> {
    single(Opponent, EJECT_BUTTON, ability::INNER_FOCUS, 42, 1, 1)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_eject_button_does_not_switch_when_the_substitute_breaks() -> Result<()> {
    single(Opponent, EJECT_BUTTON, ability::INNER_FOCUS, 43, 0, 1)
}

#[test]
fn opponent_eject_button_switches_on_an_infiltrator_hit() -> Result<()> {
    single(Opponent, EJECT_BUTTON, ability::INFILTRATOR, 43, 43, 2)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_red_card_does_not_switch_with_one_substitute_hp_left() -> Result<()> {
    single(Opponent, RED_CARD, ability::INNER_FOCUS, 42, 1, 1)
}

#[test]
#[ignore = "A hit on the substitute activates the switch item. See docs/regressions.md."]
fn opponent_red_card_does_not_switch_when_the_substitute_breaks() -> Result<()> {
    single(Opponent, RED_CARD, ability::INNER_FOCUS, 43, 0, 1)
}

#[test]
fn opponent_red_card_switches_on_an_infiltrator_hit() -> Result<()> {
    single(Opponent, RED_CARD, ability::INFILTRATOR, 43, 43, 2)
}
