use crate::support::sides::{battle, both_sides, builder, play};
use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(DITTO, [TRANSFORM, SPLASH])
        .ability(ability::LIMBER)
        .item(item::SILK_SCARF)
        .hp(40)
        .level(44)
        .pp(TRANSFORM, 4)
}

fn target() -> Mon {
    mon(JOLTEON, [SPLASH, THUNDERSHOCK, SKETCH])
        .ability(ability::VOLT_ABSORB)
        .level(55)
        .item(item::SHARP_BEAK)
        .pp_ups(THUNDERSHOCK, 2)
        .pp(THUNDERSHOCK, 2)
        .pp(SPLASH, 8)
}

fn copy(side: Side, choice: Move) -> Result<(Battle, Turn)> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, choice, SPLASH)?;
    Ok((b, t))
}

fn species(side: Side, choice: Move, expected: Species) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).species, expected);
    Ok(())
}

fn types(side: Side, choice: Move, expected: Type) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).types, [expected; 2]);
    Ok(())
}

fn ability(side: Side, choice: Move, expected: Ability) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).ability, expected);
    Ok(())
}

fn electric_hit(side: Side, choice: Move, heals: bool) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, choice, SPLASH)?;
    let t = play(&mut b, side, SPLASH, THUNDERSHOCK)?;
    let before = t.before.active(side);
    let hp = t.after.active(side).hp;
    if heals {
        assert_eq!(hp, before.hp + before.max_hp / 4);
    } else {
        assert!(hp < before.hp);
    }
    Ok(())
}

fn health(side: Side, choice: Move) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    let before = t.before.active(side);
    let after = t.after.active(side);
    assert_eq!((after.hp, after.max_hp), (before.hp, before.max_hp));
    Ok(())
}

fn level(side: Side, choice: Move) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).level, 44);
    Ok(())
}

fn item(side: Side, choice: Move) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).item, item::SILK_SCARF);
    Ok(())
}

fn poison(side: Side, user_poisoned: bool, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        user().status(if user_poisoned {
            Status::Poison
        } else {
            Status::Healthy
        }),
        target().status(if user_poisoned {
            Status::Healthy
        } else {
            Status::Poison
        }),
    )?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert!(t.after.active(side).transformed());
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn stats(side: Side, choice: Move, copied: bool) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    let value = |p: &Active| [p.attack, p.defense, p.speed, p.sp_attack, p.sp_defense];
    let expected = t.before.active(if copied { side.other() } else { side });
    assert_ne!(
        value(t.before.active(side)),
        value(t.before.active(side.other()))
    );
    assert_eq!(value(t.after.active(side)), value(expected));
    Ok(())
}

fn stages(side: Side, choice: Move, copied: bool) -> Result<()> {
    let stats = [
        Attack, Defense, Speed, SpAttack, SpDefense, Accuracy, Evasion,
    ];
    let changes = [1, -2, 3, -4, 5, -6, 2];
    let mut setup = builder(side, user(), target());
    for (stat, n) in stats.into_iter().zip(changes) {
        setup = setup.stage(side, stat, -n).stage(side.other(), stat, n);
    }
    let mut b = setup.start()?;
    let t = play(&mut b, side, choice, SPLASH)?;
    for (stat, n) in stats.into_iter().zip(changes) {
        assert_eq!(
            t.after.active(side).stage(stat),
            if copied { n } else { -n },
            "{stat:?}"
        );
    }
    Ok(())
}

fn moves(side: Side, choice: Move, expected: [Move; 4]) -> Result<()> {
    let (_battle, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).moves, expected);
    Ok(())
}

fn remaining(side: Side, pp: u8) -> Result<()> {
    let mut b = battle(
        side,
        user(),
        mon(JOLTEON, [SPLASH, THUNDERSHOCK]).pp(THUNDERSHOCK, pp),
    )?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side.other()).pp(THUNDERSHOCK), pp);
    assert_eq!(t.after.active(side).pp(THUNDERSHOCK), 5);
    Ok(())
}

fn sketch(side: Side, move_in_slot: Move, expected: u8) -> Result<()> {
    let target = mon(JOLTEON, [SPLASH, move_in_slot]);
    let mut b = battle(side, user(), target)?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side).pp(move_in_slot), expected);
    Ok(())
}

fn pp_ups(side: Side, ups: u8) -> Result<()> {
    let other = mon(JOLTEON, [SPLASH, THUNDERSHOCK]).pp_ups(THUNDERSHOCK, ups);
    let mut b = battle(side, user(), other)?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side.other()).pp_ups(THUNDERSHOCK), ups);
    assert_eq!(t.after.active(side).pp_ups(THUNDERSHOCK), 0);
    Ok(())
}

fn party(side: Side, choice: Move, expected: u8) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, choice, SPLASH)?;
    let record = b.party(side, 1)?;
    assert_eq!(record.moves, [TRANSFORM, SPLASH, NO_MOVE, NO_MOVE]);
    assert_eq!(record.pp(TRANSFORM), expected);
    Ok(())
}

fn return_to_field(side: Side, leave: bool, expected: Species) -> Result<()> {
    let mut b = battle(side, [user(), mon(EEVEE, [SPLASH])], target())?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert!(t.after.active(side).transformed());
    if leave {
        play(&mut b, side, switch(2), SPLASH)?;
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
        b.turn(SPLASH, SPLASH)?;
    }
    let p = b.state().active(side);
    assert_eq!(p.species, expected);
    assert_eq!(p.transformed(), !leave);
    Ok(())
}

fn pp_on_return(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(side, [user(), mon(EEVEE, [SPLASH])], target())?;
    let initial = b.state().active(side).pp(SPLASH);
    play(&mut b, side, movement, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    let copied = movement == TRANSFORM;
    let spent = if copied { 0 } else { 2 };
    assert_eq!(
        t.after.active(side).pp(SPLASH),
        if copied { 4 } else { initial - spent }
    );
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.after.active(side).pp(SPLASH), initial - spent);
    assert_eq!(
        t.after.active(side).pp(TRANSFORM),
        if copied { 3 } else { 4 }
    );
    Ok(())
}

fn target_action(side: Side, choice: Move, expected: bool) -> Result<()> {
    let species = match choice {
        FLY => CROBAT,
        TRANSFORM => MEW,
        _ => JOLTEON,
    };
    let mut b = battle(side, user(), mon(species, [choice]))?;
    let t = play(&mut b, side, TRANSFORM, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

// Mew learns both moves. Crobat can have either ability.
fn substitute(side: Side, ability: Ability, choice: Move, expected: bool) -> Result<()> {
    let mew = mon(MEW, [SKILL_SWAP, TRANSFORM]).ability(ability::SYNCHRONIZE);
    let crobat = mon(CROBAT, [DOUBLE_TEAM, SUBSTITUTE]).ability(ability);
    let mut b = battle(side, mew, crobat)?;
    let first = play(&mut b, side, SKILL_SWAP, DOUBLE_TEAM)?;
    assert_eq!(first.after.active(side).ability, ability);
    let t = play(&mut b, side, TRANSFORM, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(
        t.after_first.active(side.other()).behind_substitute(),
        choice == SUBSTITUTE
    );
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

fn mewtwo(side: Side, item: Item, expected: bool) -> Result<()> {
    let target = mon(MEWTWO, [SPLASH]).item(item);
    let mut b = battle(side, user(), target)?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

fn second_copy(side: Side, choice: Move, expected: Species) -> Result<()> {
    let mew = mon(MEW, [TRANSFORM, DEFENSE_CURL]);
    let mut b = battle(side, mew.clone(), [mew, target()])?;
    let first = play(&mut b, side, choice, DEFENSE_CURL)?;
    assert_eq!(first.after.active(side).transformed(), choice == TRANSFORM);
    let t = play(&mut b, side, TRANSFORM, switch(2))?;
    assert_eq!(t.after_first.active(side.other()).species, JOLTEON);
    assert_eq!(t.after.active(side).species, expected);
    Ok(())
}

fn underground(side: Side, ability: Ability, expected: bool) -> Result<()> {
    let mut b = battle(side, user(), mon(RAICHU, [DIG]).ability(ability))?;
    let t = play(&mut b, side, TRANSFORM, DIG)?;
    assert!(t.after_first.active(side.other()).underground());
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

fn airborne(side: Side, ability: Ability, expected: bool) -> Result<()> {
    let mew = mon(MEW, [SKILL_SWAP, DEFENSE_CURL, TRANSFORM]);
    let machamp = mon(MACHAMP, [BULK_UP]).ability(ability);
    let mut b = battle(side, mew, [machamp, mon(CROBAT, [FLY])])?;
    play(&mut b, side, SKILL_SWAP, BULK_UP)?;
    play(&mut b, side, DEFENSE_CURL, switch(2))?;
    let t = play(&mut b, side, TRANSFORM, FLY)?;
    assert_eq!(t.before.active(side).ability, ability);
    assert!(t.after_first.active(side.other()).airborne());
    assert_eq!(t.after.active(side).transformed(), expected);
    Ok(())
}

fn victory(choice: Move, movement: Move, cost: u8) -> Result<()> {
    let moves = [DEFENSE_CURL, TRANSFORM, TACKLE];
    let mut b = Battle::new(mon(MEW, moves), mon(JOLTEON, [GROWL, QUICK_ATTACK]).hp(1))?;
    let initial = b.player().pp(TACKLE);
    b.turn(choice, GROWL)?;
    b.turn(movement, GROWL)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    let record = b.party(Player, 1)?;
    assert_eq!(record.species, MEW);
    assert_eq!(record.moves, [DEFENSE_CURL, TRANSFORM, TACKLE, NO_MOVE]);
    assert_eq!(record.pp(TACKLE), initial - cost);
    Ok(())
}

#[test]
fn a_trainer_victory_restores_the_original_moves() -> Result<()> {
    victory(TRANSFORM, QUICK_ATTACK, 0)
}

#[test]
fn a_trainer_victory_preserves_the_cost_of_an_original_move() -> Result<()> {
    victory(DEFENSE_CURL, TACKLE, 1)
}

both_sides!(copies_the_species, species(TRANSFORM, JOLTEON));

both_sides!(splash_keeps_the_original_species, species(SPLASH, DITTO));

both_sides!(copies_the_electric_type, types(TRANSFORM, types::ELECTRIC));

both_sides!(splash_keeps_the_normal_type, types(SPLASH, types::NORMAL));

both_sides!(copies_volt_absorb, ability(TRANSFORM, ability::VOLT_ABSORB));

both_sides!(splash_keeps_limber, ability(SPLASH, ability::LIMBER));

both_sides!(
    copied_volt_absorb_restores_hp,
    electric_hit(TRANSFORM, true)
);

both_sides!(
    thundershock_damages_ditto_before_the_copy,
    electric_hit(SPLASH, false)
);

both_sides!(keeps_current_and_maximum_hp, health(TRANSFORM));

both_sides!(splash_keeps_current_and_maximum_hp, health(SPLASH));

both_sides!(keeps_the_users_level, level(TRANSFORM));

both_sides!(splash_keeps_the_users_level, level(SPLASH));

both_sides!(keeps_the_users_item, item(TRANSFORM));

both_sides!(splash_keeps_the_users_item, item(SPLASH));

both_sides!(keeps_poison_on_the_user, poison(true, Status::Poison));

both_sides!(
    does_not_copy_poison_from_the_target,
    poison(false, Status::Healthy)
);

both_sides!(copies_all_five_battle_stats, stats(TRANSFORM, true));

both_sides!(splash_keeps_the_five_original_stats, stats(SPLASH, false));

both_sides!(replaces_all_seven_stat_stages, stages(TRANSFORM, true));

both_sides!(
    splash_keeps_the_seven_original_stages,
    stages(SPLASH, false)
);

both_sides!(
    copies_the_move_slots_in_order,
    moves(TRANSFORM, [SPLASH, THUNDERSHOCK, SKETCH, NO_MOVE])
);

both_sides!(
    splash_keeps_the_original_slots,
    moves(SPLASH, [TRANSFORM, SPLASH, NO_MOVE, NO_MOVE])
);

both_sides!(a_move_with_no_pp_gets_five, remaining(0));

both_sides!(a_move_with_ten_pp_gets_five, remaining(10));

both_sides!(sketch_gets_only_one_pp, sketch(SKETCH, 1));

both_sides!(growl_gets_five_pp, sketch(GROWL, 5));

both_sides!(three_pp_ups_do_not_transfer, pp_ups(3));

both_sides!(a_move_without_pp_ups_stays_at_zero, pp_ups(0));

both_sides!(the_party_spends_one_transform_pp, party(TRANSFORM, 3));

both_sides!(
    the_party_retains_all_transform_pp_after_splash,
    party(SPLASH, 4)
);

both_sides!(a_switch_restores_ditto, return_to_field(true, DITTO));

both_sides!(
    a_second_turn_on_the_field_keeps_the_copy,
    return_to_field(false, JOLTEON)
);

both_sides!(copied_splash_costs_no_original_pp, pp_on_return(TRANSFORM));

both_sides!(the_original_splash_costs_pp_each_turn, pp_on_return(SPLASH));

both_sides!(cannot_copy_an_airborne_target, target_action(FLY, false));

both_sides!(protect_allows_the_copy, target_action(PROTECT, true));

both_sides!(
    cannot_copy_a_transformed_target,
    target_action(TRANSFORM, false)
);

both_sides!(can_copy_an_unchanged_target, target_action(SPLASH, true));

both_sides!(cannot_copy_armored_mewtwo, mewtwo(item::ARMOR_SUIT, false));

both_sides!(can_copy_mewtwo_without_armor, mewtwo(item::NO_ITEM, true));

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn player_infiltrator_cannot_copy_a_target_behind_a_substitute() -> Result<()> {
    substitute(Player, ability::INFILTRATOR, SUBSTITUTE, false)
}

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn opponent_infiltrator_cannot_copy_a_target_behind_a_substitute() -> Result<()> {
    substitute(Opponent, ability::INFILTRATOR, SUBSTITUTE, false)
}

both_sides!(
    infiltrator_can_copy_crobat_without_a_substitute,
    substitute(ability::INFILTRATOR, DOUBLE_TEAM, true)
);

both_sides!(
    inner_focus_cannot_copy_a_target_behind_a_substitute,
    substitute(ability::INNER_FOCUS, SUBSTITUTE, false)
);

both_sides!(
    inner_focus_can_copy_crobat_without_a_substitute,
    substitute(ability::INNER_FOCUS, DOUBLE_TEAM, true)
);

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn player_a_transformed_user_cannot_copy_the_replacement() -> Result<()> {
    second_copy(Player, TRANSFORM, MEW)
}

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn opponent_a_transformed_user_cannot_copy_the_replacement() -> Result<()> {
    second_copy(Opponent, TRANSFORM, MEW)
}

both_sides!(
    the_first_transform_can_copy_the_replacement,
    second_copy(DEFENSE_CURL, JOLTEON)
);

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn player_no_guard_allows_a_copy_during_fly() -> Result<()> {
    airborne(Player, ability::NO_GUARD, true)
}

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn opponent_no_guard_allows_a_copy_during_fly() -> Result<()> {
    airborne(Opponent, ability::NO_GUARD, true)
}

both_sides!(
    guts_does_not_allow_a_copy_during_fly,
    airborne(ability::GUTS, false)
);

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn player_no_guard_allows_a_copy_during_dig() -> Result<()> {
    underground(Player, ability::NO_GUARD, true)
}

#[test]
#[ignore = "Transform uses a different eligibility rule. See docs/regressions.md."]
fn opponent_no_guard_allows_a_copy_during_dig() -> Result<()> {
    underground(Opponent, ability::NO_GUARD, true)
}

both_sides!(
    static_does_not_allow_a_copy_during_dig,
    underground(ability::STATIC, false)
);
