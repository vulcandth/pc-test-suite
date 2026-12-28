use crate::support::sides::{battle, both_sides, held, play};
use item::{AIR_BALLOON, EJECT_BUTTON, LIFE_ORB, MARANGABERRY, NO_ITEM, RED_CARD, SHELL_BELL};
use pc_test_suite::prelude::*;

// Compare the same attacker's delayed hit with a direct special attack.
fn impact(b: &mut Battle, side: Side, movement: Move) -> Result<Turn> {
    let first = play(b, side, movement, SPLASH)?;
    if movement != FUTURE_SIGHT {
        return Ok(first);
    }
    b.turn(SPLASH, SPLASH)?;
    b.turn(SPLASH, SPLASH)
}

fn target() -> Mon {
    mon(SNORLAX, [SPLASH]).ability(ability::IMMUNITY)
}

fn attacker(movement: Move) -> Mon {
    mon(MEW, [movement, SPLASH])
}

fn moxie(side: Side, movement: Move, expected: i8) -> Result<()> {
    let user = mon(GYARADOS, [movement, SPLASH]).ability(ability::MOXIE);
    let mut b = battle(side, user, [target().hp(1), mon(EEVEE, [SPLASH])])?;
    impact(&mut b, side, movement)?;
    assert_eq!(b.party(side.other(), 1)?.hp, 0);
    assert_eq!(b.state().active(side).stage(Attack), expected);
    Ok(())
}

fn recoil(side: Side, item: Item, expected: bool) -> Result<()> {
    let mut b = battle(side, attacker(FUTURE_SIGHT).item(item), target())?;
    let t = impact(&mut b, side, FUTURE_SIGHT)?;
    let user = t.before.active(side);
    assert!(t.after.active(side.other()).hp < t.before.active(side.other()).hp);
    let loss = if expected { user.max_hp / 10 } else { 0 };
    assert_eq!(user.hp - t.after.active(side).hp, loss);
    Ok(())
}

fn before_hit(side: Side, movement: Move, expected: bool) -> Result<()> {
    let mut b = battle(side, attacker(movement).item(LIFE_ORB), target())?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let user = t.before.active(side);
    let loss = if expected { user.max_hp / 10 } else { 0 };
    assert_eq!(user.hp - t.after.active(side).hp, loss);
    Ok(())
}

fn shell_bell(side: Side, movement: Move, heals: bool) -> Result<()> {
    let mut b = battle(side, attacker(movement).item(SHELL_BELL).hp(80), target())?;
    let t = impact(&mut b, side, movement)?;
    let damage = t.before.active(side.other()).hp - t.after.active(side.other()).hp;
    assert!(damage >= 8);
    let gain = if heals { damage / 8 } else { 0 };
    assert_eq!(t.after.active(side).hp - t.before.active(side).hp, gain);
    Ok(())
}

fn switch_item(side: Side, movement: Move, item: Item, expected: u8) -> Result<()> {
    let user = [attacker(movement), mon(PIKACHU, [SPLASH])];
    let team = [target().item(item), mon(EEVEE, [SPLASH])];
    let mut b = battle(side, user, team)?;
    let t = impact(&mut b, side, movement)?;
    assert!(b.party(side.other(), 1)?.hp < t.before.active(side.other()).hp);
    let switched = if item == RED_CARD { side } else { side.other() };
    assert_eq!(t.after.active(switched).slot, expected);
    assert_eq!(
        b.party(side.other(), 1)?.item,
        if expected == 1 { item } else { NO_ITEM }
    );
    Ok(())
}

fn target_item(side: Side, item: Item, expected: Item) -> Result<()> {
    let mut b = battle(side, attacker(FUTURE_SIGHT), target().item(item))?;
    let t = impact(&mut b, side, FUTURE_SIGHT)?;
    assert!(t.after.active(side.other()).hp < t.before.active(side.other()).hp);
    held(&b, side.other(), expected)
}

fn maranga(side: Side, item: Item, expected: i8) -> Result<()> {
    let mut b = battle(side, attacker(FUTURE_SIGHT), target().item(item))?;
    let t = impact(&mut b, side, FUTURE_SIGHT)?;
    assert!(t.after.active(side.other()).hp < t.before.active(side.other()).hp);
    assert_eq!(t.after.active(side.other()).stage(SpDefense), expected);
    Ok(())
}

// The original user leaves before the delayed hit. The replacement can have
// the same species, ability and item. The party slot identifies the attacker.
fn observer(side: Side, same_species: bool) -> Result<()> {
    let user = if same_species {
        mon(GYARADOS, [FUTURE_SIGHT]).ability(ability::MOXIE)
    } else {
        mon(MEW, [FUTURE_SIGHT])
    };
    let reserve = mon(GYARADOS, [SPLASH]).ability(ability::MOXIE);
    let mut b = battle(
        side,
        [user, reserve],
        [target().hp(1), mon(EEVEE, [SPLASH])],
    )?;
    play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.party(side.other(), 1)?.hp, 0);
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(t.after.active(side).stage(Attack), 0);
    Ok(())
}

fn orb_switch(side: Side, return_to_field: bool, reserve_item: Item) -> Result<()> {
    let first = attacker(FUTURE_SIGHT).item(LIFE_ORB);
    let reserve = mon(EEVEE, [SPLASH]).item(reserve_item);
    let mut b = battle(side, [first, reserve], target())?;
    play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = if return_to_field {
        play(&mut b, side, switch(1), SPLASH)?
    } else {
        b.turn(SPLASH, SPLASH)?
    };
    assert!(t.after.active(side.other()).hp < t.before.active(side.other()).hp);
    let original = b.party(side, 1)?;
    let cost = if return_to_field {
        original.max_hp / 10
    } else {
        0
    };
    assert_eq!(original.max_hp - original.hp, cost);
    let other = b.party(side, 2)?;
    assert_eq!(other.hp, other.max_hp);
    Ok(())
}

// Two level 50 Snorlax have 85 Special Attack and 130 Special Defense.
// At full damage, divide 22 × 120 × Attack by Defense and by 50, then add 2.
fn stats(side: Side, first: Move, second: Move, expected: u16) -> Result<()> {
    let user = mon(SNORLAX, [FUTURE_SIGHT, SPLASH, NASTY_PLOT])
        .ability(ability::IMMUNITY)
        .evs([0, 0, 0, 4, 0, 0]);
    let foe = mon(SNORLAX, [SPLASH, AMNESIA]).ability(ability::IMMUNITY);
    let mut b = battle(side, user, foe)?;
    let change = |b: &mut Battle, movement| {
        if movement == AMNESIA {
            play(b, side, SPLASH, AMNESIA)
        } else {
            play(b, side, movement, SPLASH)
        }
    };
    change(&mut b, first)?;
    // The roll can occur at selection or impact. Keep both paths at full damage.
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let start = play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    change(&mut b, second)?;
    b.optional_roll_in(24, 23).optional_roll_in(16, 15);
    let t = b.turn(SPLASH, SPLASH)?;
    let before = t.before.active(side.other());
    assert_eq!(
        t.before.active(side).stage(SpAttack),
        if first == NASTY_PLOT || second == NASTY_PLOT {
            2
        } else {
            0
        }
    );
    assert_eq!(
        before.stage(SpDefense),
        if first == AMNESIA || second == AMNESIA {
            2
        } else {
            0
        }
    );
    let rolled = start
        .optional_ranges
        .iter()
        .chain(&t.optional_ranges)
        .any(|&r| r == (16, 15));
    assert!(rolled, "no damage roll");
    assert_eq!(before.hp - t.after.active(side.other()).hp, expected);
    Ok(())
}

#[test]
#[ignore = "Scarlet and Violet comparison. See Moxie after Future Sight in docs/regressions.md."]
fn player_sv_future_sight_knockout_does_not_activate_moxie() -> Result<()> {
    moxie(Player, FUTURE_SIGHT, 0)
}

#[test]
#[ignore = "Scarlet and Violet comparison. See Moxie after Future Sight in docs/regressions.md."]
fn opponent_sv_future_sight_knockout_does_not_activate_moxie() -> Result<()> {
    moxie(Opponent, FUTURE_SIGHT, 0)
}

both_sides!(swift_knockout_activates_moxie, moxie(SWIFT, 1));

both_sides!(
    life_orb_has_no_cost_when_the_attack_is_set,
    before_hit(FUTURE_SIGHT, false)
);

both_sides!(
    life_orb_costs_hp_on_the_turn_of_swift,
    before_hit(SWIFT, true)
);

both_sides!(
    life_orb_costs_hp_when_future_sight_hits,
    recoil(LIFE_ORB, true)
);

both_sides!(the_hit_costs_no_hp_without_life_orb, recoil(NO_ITEM, false));

both_sides!(
    shell_bell_does_not_heal_after_future_sight,
    shell_bell(FUTURE_SIGHT, false)
);

both_sides!(shell_bell_heals_after_swift, shell_bell(SWIFT, true));

both_sides!(
    red_card_stays_after_future_sight,
    switch_item(FUTURE_SIGHT, RED_CARD, 1)
);

both_sides!(
    red_card_switches_the_attacker_after_swift,
    switch_item(SWIFT, RED_CARD, 2)
);

both_sides!(
    eject_button_stays_after_future_sight,
    switch_item(FUTURE_SIGHT, EJECT_BUTTON, 1)
);

both_sides!(
    eject_button_switches_the_target_after_swift,
    switch_item(SWIFT, EJECT_BUTTON, 2)
);

both_sides!(
    future_sight_bursts_air_balloon,
    target_item(AIR_BALLOON, NO_ITEM)
);

both_sides!(
    future_sight_leaves_a_red_card_in_place,
    target_item(RED_CARD, RED_CARD)
);

both_sides!(
    future_sight_consumes_maranga,
    target_item(MARANGABERRY, NO_ITEM)
);

both_sides!(
    future_sight_does_not_consume_kee,
    target_item(item::KEE_BERRY, item::KEE_BERRY)
);

both_sides!(
    maranga_raises_special_defense_on_impact,
    maranga(MARANGABERRY, 1)
);

both_sides!(
    no_special_defense_change_without_maranga,
    maranga(NO_ITEM, 0)
);

both_sides!(
    moxie_does_not_reward_a_reserve_for_mews_knockout,
    observer(false)
);

both_sides!(
    a_second_gyarados_cannot_claim_the_first_gyarados_knockout,
    observer(true)
);

both_sides!(
    life_orb_does_not_charge_the_user_on_the_bench,
    orb_switch(false, NO_ITEM)
);

both_sides!(
    the_replacements_own_life_orb_does_not_cost_hp,
    orb_switch(false, LIFE_ORB)
);

both_sides!(
    life_orb_costs_hp_when_the_user_returns_before_impact,
    orb_switch(true, NO_ITEM)
);

both_sides!(
    unchanged_special_stats_give_the_base_damage,
    stats(SPLASH, SPLASH, 36)
);

both_sides!(
    nasty_plot_before_future_sight_increases_damage,
    stats(NASTY_PLOT, SPLASH, 71)
);

both_sides!(
    nasty_plot_after_future_sight_increases_damage,
    stats(SPLASH, NASTY_PLOT, 71)
);

both_sides!(
    amnesia_before_future_sight_reduces_damage,
    stats(AMNESIA, SPLASH, 19)
);

both_sides!(
    amnesia_after_future_sight_reduces_damage,
    stats(SPLASH, AMNESIA, 19)
);
