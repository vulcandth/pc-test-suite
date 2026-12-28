use super::*;

fn kick(side: Side, setup: Move) -> Result<()> {
    let attacker = mon(SNORLAX, [DOUBLE_KICK]);
    let defender = mon(EEVEE, [setup]);
    let mut b = match side {
        Player => Battle::new(attacker, defender)?,
        Opponent => Battle::new(defender, attacker)?,
    };
    for _ in 0..2 {
        b.roll_in(24, 23).roll_in(16, 15);
    }
    let t = match side {
        Player => b.turn(DOUBLE_KICK, setup)?,
        Opponent => b.turn(setup, DOUBLE_KICK)?,
    };
    assert_eq!(t.first, side.other());
    assert_eq!(t.hits.len(), 2);
    let first = t.hits[0];
    let second = t.hits[1];
    if setup == SUBSTITUTE {
        assert!(first.hit_substitute);
        assert_eq!(first.substitute_damage(), 32);
        assert_eq!(first.damage(), 0);
    } else {
        assert!(!first.hit_substitute);
        assert_eq!(first.damage(), second.damage());
    }
    assert!(!second.hit_substitute);
    assert_eq!(second.substitute_before, 0);
    assert_eq!(second.hp_before, first.hp_after);
    assert!(second.damage() > 0);
    let target = t.after.active(side.other());
    assert!(!target.behind_substitute());
    assert_eq!(target.substitute_hp, 0);
    Ok(())
}

#[test]
fn player_first_kick_breaks_the_substitute() -> Result<()> {
    kick(Player, SUBSTITUTE)
}

#[test]
fn player_both_kicks_hit_without_a_substitute() -> Result<()> {
    kick(Player, SPLASH)
}

#[test]
fn opponent_first_kick_breaks_the_substitute() -> Result<()> {
    kick(Opponent, SUBSTITUTE)
}

#[test]
fn opponent_both_kicks_hit_without_a_substitute() -> Result<()> {
    kick(Opponent, SPLASH)
}

fn doll(move_used: Move, level: u8, left: u16) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [move_used, SPLASH]).level(level),
    )?;
    b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(b.player().substitute_hp, 32);
    let t = b.turn(SPLASH, move_used)?;
    let hit = t.hits[0];
    assert!(hit.hit_substitute);
    assert_eq!(hit.substitute_before, 32);
    assert_eq!(hit.substitute_after, left);
    assert_eq!(hit.substitute_damage(), 32 - left);
    assert_eq!(hit.damage(), 0);
    assert_eq!(t.after.player.behind_substitute(), left > 0);
    assert_eq!(t.after.player.substitute_hp, left);
    Ok(())
}

#[test]
fn one_hp_left_keeps_the_substitute() -> Result<()> {
    doll(SEISMIC_TOSS, 31, 1)
}

#[test]
fn exact_damage_breaks_the_substitute() -> Result<()> {
    doll(SEISMIC_TOSS, 32, 0)
}

#[test]
fn extra_damage_ends_at_the_substitute() -> Result<()> {
    doll(SEISMIC_TOSS, 33, 0)
}

#[test]
fn false_swipe_can_break_a_substitute() -> Result<()> {
    doll(FALSE_SWIPE, 80, 0)
}

fn bypass(movement: Move, ability: Ability, expected: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(CROBAT, [SPLASH, movement]).ability(ability),
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    b.turn(SPLASH, SUBSTITUTE)?;
    let t = b.turn(movement, SPLASH)?;
    let hit = t.hits[0];
    assert_eq!(hit.hit_substitute, !expected);
    assert_eq!(hit.substitute_damage() > 0, !expected);
    assert_eq!(hit.damage() > 0, expected);
    Ok(())
}

#[test]
fn infiltrator_tackle_reaches_the_holder() -> Result<()> {
    bypass(TACKLE, ability::INFILTRATOR, true)
}

#[test]
fn inner_focus_tackle_hits_the_substitute() -> Result<()> {
    bypass(TACKLE, ability::INNER_FOCUS, false)
}

#[test]
fn hyper_voice_reaches_the_holder_without_infiltrator() -> Result<()> {
    bypass(HYPER_VOICE, ability::INNER_FOCUS, true)
}

#[test]
fn hyper_voice_also_works_with_infiltrator() -> Result<()> {
    bypass(HYPER_VOICE, ability::INFILTRATOR, true)
}

fn toss(ability: Ability, count: usize, loss: u16) -> Result<()> {
    let mut b = Battle::new(
        mon(KANGASKHAN, [SPLASH, SEISMIC_TOSS]).ability(ability),
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
    )?;
    b.turn(SPLASH, SUBSTITUTE)?;
    let t = b.turn(SEISMIC_TOSS, SPLASH)?;
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.hits[0].substitute_damage(), 32);
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, loss);
    Ok(())
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn parental_bond_reaches_the_holder_after_the_break() -> Result<()> {
    toss(ability::PARENTAL_BOND, 2, 50)
}

#[test]
fn an_ordinary_toss_stops_after_the_break() -> Result<()> {
    toss(ability::EARLY_BIRD, 1, 0)
}

#[test]
fn a_new_substitute_starts_with_full_hp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SUBSTITUTE]),
        mon(SNORLAX, [DRAGON_RAGE, SPLASH]),
    )?;
    let broken = b.turn(SUBSTITUTE, DRAGON_RAGE)?;
    assert_eq!(broken.after.player.substitute_hp, 0);
    let next = b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(next.after.player.substitute_hp, 32);
    Ok(())
}

#[test]
fn an_existing_substitute_keeps_the_damage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SUBSTITUTE]), mon(SNORLAX, [SONIC_BOOM, SPLASH]))?;
    let damaged = b.accuracy_roll(Opponent, 0).turn(SUBSTITUTE, SONIC_BOOM)?;
    assert_eq!(damaged.after.player.substitute_hp, 12);
    let next = b.turn(SUBSTITUTE, SPLASH)?;
    assert_eq!(next.after.player.substitute_hp, 12);
    Ok(())
}

// Eevee has a 32 HP substitute. Mew has a 43 HP substitute and can take Ghost damage.
fn bond(
    side: Side,
    movement: Move,
    species: Species,
    level: u8,
    setup: Move,
    expected: u16,
) -> Result<()> {
    let user = mon(KANGASKHAN, [SPLASH, movement])
        .level(level)
        .ability(ability::PARENTAL_BOND);
    let target = mon(species, [SUBSTITUTE, SPLASH]);
    let mut b = match side {
        Player => Battle::new(user, target)?,
        Opponent => Battle::new(target, user)?,
    };
    let t = match side {
        Player => {
            b.turn(SPLASH, setup)?;
            b.accuracy_roll(side, 0).turn(movement, SPLASH)?
        }
        Opponent => {
            b.turn(setup, SPLASH)?;
            b.accuracy_roll(side, 0).turn(SPLASH, movement)?
        }
    };
    assert_eq!(t.hits.len(), 2);
    let first = t.hits[0];
    let second = t.hits[1];
    assert_eq!(first.hit_substitute, setup == SUBSTITUTE);
    assert_eq!(second.hit_substitute, expected == 0);
    if expected == 0 {
        assert_eq!(first.substitute_after, 1);
        assert_eq!(second.substitute_damage(), 1);
    }
    assert_eq!(second.damage(), expected);
    Ok(())
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn opponent_seismic_toss_reaches_the_holder_after_the_break() -> Result<()> {
    bond(Opponent, SEISMIC_TOSS, EEVEE, 50, SUBSTITUTE, 50)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn seismic_toss_uses_its_level_after_an_exact_break() -> Result<()> {
    bond(Player, SEISMIC_TOSS, EEVEE, 32, SUBSTITUTE, 32)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn seismic_toss_uses_its_level_one_above_the_break() -> Result<()> {
    bond(Player, SEISMIC_TOSS, EEVEE, 33, SUBSTITUTE, 33)
}

#[test]
#[ignore = "An intact substitute prevents the second Parental Bond strike. See docs/regressions.md."]
fn one_point_short_of_a_break_keeps_the_second_toss_on_the_substitute() -> Result<()> {
    bond(Player, SEISMIC_TOSS, EEVEE, 31, SUBSTITUTE, 0)
}

#[test]
fn level_32_without_a_substitute() -> Result<()> {
    bond(Player, SEISMIC_TOSS, EEVEE, 32, SPLASH, 32)
}

#[test]
fn level_33_without_a_substitute() -> Result<()> {
    bond(Player, SEISMIC_TOSS, EEVEE, 33, SPLASH, 33)
}

#[test]
fn level_50_without_a_substitute() -> Result<()> {
    bond(Opponent, SEISMIC_TOSS, EEVEE, 50, SPLASH, 50)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn night_shade_uses_its_level_after_a_break() -> Result<()> {
    bond(Player, NIGHT_SHADE, MEW, 50, SUBSTITUTE, 50)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn opponent_night_shade_uses_its_level_after_a_break() -> Result<()> {
    bond(Opponent, NIGHT_SHADE, MEW, 50, SUBSTITUTE, 50)
}

#[test]
fn night_shade_without_a_substitute() -> Result<()> {
    bond(Player, NIGHT_SHADE, MEW, 50, SPLASH, 50)
}

#[test]
fn opponent_night_shade_without_a_substitute() -> Result<()> {
    bond(Opponent, NIGHT_SHADE, MEW, 50, SPLASH, 50)
}

#[test]
fn dragon_rage_keeps_its_power_after_a_break() -> Result<()> {
    bond(Player, DRAGON_RAGE, EEVEE, 50, SUBSTITUTE, 40)
}

#[test]
fn dragon_rage_without_a_substitute() -> Result<()> {
    bond(Player, DRAGON_RAGE, EEVEE, 50, SPLASH, 40)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn player_super_fang_halves_hp_after_the_break() -> Result<()> {
    bond(Player, SUPER_FANG, EEVEE, 50, SUBSTITUTE, 49)
}

#[test]
fn player_super_fang_halves_the_remaining_hp_without_a_substitute() -> Result<()> {
    bond(Player, SUPER_FANG, EEVEE, 50, SPLASH, 32)
}

#[test]
#[ignore = "The second hit does 1 HP of damage after the substitute breaks. See docs/regressions.md."]
fn opponent_super_fang_halves_hp_after_the_break() -> Result<()> {
    bond(Opponent, SUPER_FANG, EEVEE, 50, SUBSTITUTE, 49)
}

#[test]
fn opponent_super_fang_halves_the_remaining_hp_without_a_substitute() -> Result<()> {
    bond(Opponent, SUPER_FANG, EEVEE, 50, SPLASH, 32)
}

fn intact(side: Side, setup: Move) -> Result<()> {
    let user = mon(KANGASKHAN, [SPLASH, TACKLE])
        .level(15)
        .ability(ability::PARENTAL_BOND);
    let target = mon(EEVEE, [SUBSTITUTE, SPLASH]);
    let mut b = match side {
        Player => Battle::new(user, target)?,
        Opponent => Battle::new(target, user)?,
    };
    let t = match side {
        Player => {
            b.turn(SPLASH, setup)?;
            b.turn(TACKLE, SPLASH)?
        }
        Opponent => {
            b.turn(setup, SPLASH)?;
            b.turn(SPLASH, TACKLE)?
        }
    };
    if setup == SUBSTITUTE {
        assert!(t.hits[0].substitute_after > 0);
    }
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.hits[1].hit_substitute, setup == SUBSTITUTE);
    assert_eq!(t.hits[1].substitute_damage() > 0, setup == SUBSTITUTE);
    Ok(())
}

#[test]
#[ignore = "An intact substitute prevents the second Parental Bond strike. See docs/regressions.md."]
fn player_tackle_hits_an_intact_substitute_twice() -> Result<()> {
    intact(Player, SUBSTITUTE)
}

#[test]
fn player_tackle_hits_a_member_twice() -> Result<()> {
    intact(Player, SPLASH)
}

#[test]
#[ignore = "An intact substitute prevents the second Parental Bond strike. See docs/regressions.md."]
fn opponent_tackle_hits_an_intact_substitute_twice() -> Result<()> {
    intact(Opponent, SUBSTITUTE)
}

#[test]
fn opponent_tackle_hits_a_member_twice() -> Result<()> {
    intact(Opponent, SPLASH)
}
