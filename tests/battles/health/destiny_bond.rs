use super::*;
use ability::{CUTE_CHARM, MAGIC_GUARD, ROCK_HEAD, STURDY};
use item::{FOCUS_BAND, FOCUS_SASH, NO_ITEM};

fn result(t: &Turn, side: Side, taken: bool) {
    assert!(t.after.active(side).fainted());
    assert_eq!(t.after.active(side.other()).fainted(), taken);
    assert_eq!(t.messages.contains("down with it!"), taken);
}

fn direct(side: Side, action: Move, defense: Ability, item: Item, attack: Move) -> Result<()> {
    let species = match defense {
        STURDY | ROCK_HEAD => GEODUDE,
        _ => CLEFAIRY,
    };
    let user = mon(JOLTEON, [action]).hp(1);
    let target = mon(species, [attack]).ability(defense).item(item);
    let mut b = battle(side, user, target)?;
    if item == FOCUS_BAND {
        b.accuracy_roll(side.other(), 0).optional_roll_in(100, 0);
    }
    let t = play(&mut b, side, action, attack)?;
    assert_eq!(t.first, side);
    assert_eq!(
        t.after_first.active(side).destiny_bond(),
        action == DESTINY_BOND
    );
    assert_eq!(t.after.active(side.other()).item, item);
    result(&t, side, action == DESTINY_BOND);
    Ok(())
}

fn activation(side: Side, sequence: &[Move], success: &[bool]) -> Result<()> {
    let user = mon(JOLTEON, [DESTINY_BOND, SPLASH]);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(sequence.len(), success.len());
    for (&action, &ok) in sequence.iter().zip(success) {
        let t = play(&mut b, side, action, SPLASH)?;
        assert_eq!(t.after.active(side).destiny_bond(), ok);
        assert_eq!(t.messages.contains("opponent with it!"), ok);
        assert_eq!(
            t.messages.contains("But it failed"),
            action == DESTINY_BOND && !ok
        );
        assert_eq!(
            t.after.active(side).pp(action),
            t.before.active(side).pp(action) - 1
        );
    }
    Ok(())
}

fn window(side: Side, first: Move, second: Move, attack: Move, taken: bool) -> Result<()> {
    let user = mon(JOLTEON, [DESTINY_BOND, SPLASH]).hp(1);
    let target = mon(SNORLAX, [SPLASH, attack]);
    let mut b = battle(side, user, target)?;
    let start = play(&mut b, side, first, SPLASH)?;
    assert_eq!(
        start.after.active(side).destiny_bond(),
        first == DESTINY_BOND
    );
    let t = play(&mut b, side, second, attack)?;
    assert_eq!(
        t.first,
        if attack == QUICK_ATTACK {
            side.other()
        } else {
            side
        }
    );
    result(&t, side, taken);
    Ok(())
}

fn residual(side: Side, status: Status, reply: Move) -> Result<()> {
    let user = mon(JOLTEON, [DESTINY_BOND]).hp(1).status(status);
    let target = mon(SNORLAX, [reply]);
    let mut b = battle(side, user, target)?;
    if reply == LEECH_SEED {
        b.accuracy_roll(side.other(), 0);
    }
    let t = play(&mut b, side, DESTINY_BOND, reply)?;
    assert!(t.after_first.active(side).destiny_bond());
    assert_eq!(t.before_residual.active(side).hp, 1);
    result(&t, side, false);
    Ok(())
}

fn paralyzed(side: Side, roll: u8, taken: bool) -> Result<()> {
    let user = mon(JOLTEON, [DESTINY_BOND]).status(Status::Paralysis).hp(1);
    let target = mon(SNORLAX, [TACKLE]).level(10);
    let mut b = battle(side, user, target)?;
    b.rolls([roll]);
    let t = play(&mut b, side, DESTINY_BOND, TACKLE)?;
    assert_eq!(t.first, side);
    result(&t, side, taken);
    Ok(())
}

fn shield(side: Side, setup: Move, taken: bool) -> Result<()> {
    let user = mon(JOLTEON, [SPLASH, DESTINY_BOND]).hp(1);
    let target = mon(SNORLAX, [SUBSTITUTE, SPLASH, TACKLE]);
    let mut b = battle(side, user, target)?;
    let first = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(
        first.after.active(side.other()).behind_substitute(),
        setup == SUBSTITUTE
    );
    let t = play(&mut b, side, DESTINY_BOND, TACKLE)?;
    result(&t, side, taken);
    Ok(())
}

fn switch_user(side: Side, action: Move) -> Result<()> {
    let team = [mon(JOLTEON, [action]), mon(EEVEE, [SPLASH]).hp(1)];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH, TACKLE]))?;
    let first = play(&mut b, side, action, SPLASH)?;
    assert_eq!(
        first.after.active(side).destiny_bond(),
        action == DESTINY_BOND
    );
    let t = play(&mut b, side, switch(2), TACKLE)?;
    assert_eq!(b.party(side, 2)?.hp, 0);
    assert!(!t.after.active(side.other()).fainted());
    t.messages.assert_absent("down with it!");
    Ok(())
}

both_sides!(
    bond_with_sturdy,
    direct(DESTINY_BOND, STURDY, NO_ITEM, TACKLE)
);
both_sides!(no_bond_with_sturdy, direct(SPLASH, STURDY, NO_ITEM, TACKLE));
both_sides!(
    bond_with_magic_guard,
    direct(DESTINY_BOND, MAGIC_GUARD, NO_ITEM, TACKLE)
);
both_sides!(
    no_bond_with_magic_guard,
    direct(SPLASH, MAGIC_GUARD, NO_ITEM, TACKLE)
);
both_sides!(
    bond_with_focus_sash,
    direct(DESTINY_BOND, ROCK_HEAD, FOCUS_SASH, TACKLE)
);
both_sides!(
    no_bond_with_focus_sash,
    direct(SPLASH, ROCK_HEAD, FOCUS_SASH, TACKLE)
);
both_sides!(
    bond_with_focus_band,
    direct(DESTINY_BOND, ROCK_HEAD, FOCUS_BAND, TACKLE)
);
both_sides!(
    no_bond_with_focus_band,
    direct(SPLASH, ROCK_HEAD, FOCUS_BAND, TACKLE)
);
both_sides!(
    bond_with_the_first_hit_of_double_kick,
    direct(DESTINY_BOND, CUTE_CHARM, NO_ITEM, DOUBLE_KICK)
);
both_sides!(
    no_bond_with_the_first_hit_of_double_kick,
    direct(SPLASH, CUTE_CHARM, NO_ITEM, DOUBLE_KICK)
);
both_sides!(
    bond_with_a_special_attack,
    direct(DESTINY_BOND, CUTE_CHARM, NO_ITEM, WATER_GUN)
);
both_sides!(
    no_bond_with_a_special_attack,
    direct(SPLASH, CUTE_CHARM, NO_ITEM, WATER_GUN)
);
both_sides!(
    bond_with_fixed_damage,
    direct(DESTINY_BOND, CUTE_CHARM, NO_ITEM, DRAGON_RAGE)
);
both_sides!(
    no_bond_with_fixed_damage,
    direct(SPLASH, CUTE_CHARM, NO_ITEM, DRAGON_RAGE)
);
both_sides!(
    the_first_use_activates,
    activation(&[DESTINY_BOND], &[true])
);
both_sides!(
    a_second_use_fails,
    activation(&[DESTINY_BOND, DESTINY_BOND], &[true, false])
);
both_sides!(
    a_third_use_can_succeed,
    activation(
        &[DESTINY_BOND, DESTINY_BOND, DESTINY_BOND],
        &[true, false, true]
    )
);
both_sides!(
    another_move_permits_a_new_bond,
    activation(&[DESTINY_BOND, SPLASH, DESTINY_BOND], &[true, false, true])
);
both_sides!(
    a_faster_hit_triggers_the_previous_bond,
    window(DESTINY_BOND, SPLASH, QUICK_ATTACK, true)
);
both_sides!(
    a_faster_hit_prevents_the_first_bond,
    window(SPLASH, DESTINY_BOND, QUICK_ATTACK, false)
);
both_sides!(
    a_slower_hit_misses_the_previous_bond,
    window(DESTINY_BOND, SPLASH, TACKLE, false)
);
both_sides!(
    a_slower_hit_triggers_a_new_bond,
    window(SPLASH, DESTINY_BOND, TACKLE, true)
);
both_sides!(
    a_failed_second_bond_spares_the_attacker,
    window(DESTINY_BOND, DESTINY_BOND, TACKLE, false)
);
both_sides!(
    the_old_bond_applies_before_a_second_attempt,
    window(DESTINY_BOND, DESTINY_BOND, QUICK_ATTACK, true)
);
both_sides!(
    a_substitute_cannot_save_the_attacker,
    shield(SUBSTITUTE, true)
);
both_sides!(an_exposed_attacker_also_faints, shield(SPLASH, true));
both_sides!(a_switch_ends_the_bond, switch_user(DESTINY_BOND));
both_sides!(
    a_switch_without_a_bond_spares_the_attacker,
    switch_user(SPLASH)
);
both_sides!(full_paralysis_prevents_a_bond, paralyzed(63, false));
both_sides!(
    a_successful_paralysis_check_allows_a_bond,
    paralyzed(64, true)
);
both_sides!(
    poison_cannot_trigger_the_bond,
    residual(Status::Poison, SPLASH)
);
both_sides!(burn_cannot_trigger_the_bond, residual(Status::Burn, SPLASH));
both_sides!(
    sandstorm_cannot_trigger_the_bond,
    residual(Status::Healthy, SANDSTORM)
);
both_sides!(
    hail_cannot_trigger_the_bond,
    residual(Status::Healthy, HAIL)
);
both_sides!(
    leech_seed_cannot_trigger_the_bond,
    residual(Status::Healthy, LEECH_SEED)
);
