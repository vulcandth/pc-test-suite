use pc_test_suite::prelude::*;

#[test]
fn full_paralysis_on_roll_63() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([63]).turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn paralyzed_user_can_act_on_roll_64() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([64]).turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}

#[test]
fn damage_roll_does_not_use_the_critical_hit_value() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    b.roll_in(16, 15).roll_in(24, 0).turn(TACKLE, SPLASH)?;
    b.messages().assert_has("A critical hit!");
    Ok(())
}

#[test]
fn the_same_damage_roll_allows_an_ordinary_hit() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    b.roll_in(16, 15).roll_in(24, 23).turn(TACKLE, SPLASH)?;
    b.messages().assert_absent("A critical hit!");
    Ok(())
}

#[test]
fn equal_limits_use_the_values_in_order() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [THUNDER_WAVE]), mon(SNORLAX, [THUNDER_WAVE]))?;
    b.roll_in(100, 90)
        .roll_in(100, 89)
        .turn(THUNDER_WAVE, THUNDER_WAVE)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}

#[test]
fn reversing_the_values_changes_the_target() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [THUNDER_WAVE]), mon(SNORLAX, [THUNDER_WAVE]))?;
    b.roll_in(100, 89)
        .roll_in(100, 90)
        .rolls([64])
        .turn(THUNDER_WAVE, THUNDER_WAVE)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn inspection_keeps_the_emulator_at_the_same_instant() -> Result<()> {
    let b = Battle::new(mon(PIKACHU, [TACKLE]), mon(EEVEE, [SPLASH]))?;
    let dots = b.emulator().gb.elapsed_dots();
    b.effective_speed(Player)?;
    b.check_action(Opponent, SPLASH)?;
    assert_eq!(b.emulator().gb.elapsed_dots(), dots);
    Ok(())
}

#[test]
fn fresh_battles_replay_the_same_seed() -> Result<()> {
    let setup = Battle::builder(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH])).seed(12345);
    let mut a = setup.clone().start()?;
    let mut b = setup.start()?;
    for _ in 0..3 {
        assert_eq!(a.turn(TACKLE, SPLASH)?, b.turn(TACKLE, SPLASH)?);
    }
    Ok(())
}

fn paralysis() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )
}

#[test]
fn an_optional_byte_can_stop_the_move() -> Result<()> {
    let mut b = paralysis()?;
    let t = b.optional_rolls([63, 64]).turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.optional_rolls, [63]);
    assert_eq!(t.after.player.stage(Attack), 0);
    Ok(())
}

#[test]
fn a_required_byte_takes_priority_over_an_optional_byte() -> Result<()> {
    let mut b = paralysis()?;
    let t = b
        .optional_rolls([63])
        .rolls([64])
        .turn(SWORDS_DANCE, SPLASH)?;
    assert!(t.optional_rolls.is_empty());
    assert_eq!(t.after.player.stage(Attack), 2);
    Ok(())
}

#[test]
fn an_unused_optional_byte_expires_at_the_end_of_the_turn() -> Result<()> {
    let mut b = paralysis()?;
    b.optional_rolls([64, 63]).turn(SWORDS_DANCE, SPLASH)?;
    let t = b.optional_rolls([64]).turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.optional_rolls, [64]);
    assert_eq!(t.after.player.stage(Attack), 4);
    Ok(())
}

#[test]
fn range_checks_do_not_use_optional_bytes() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = b.optional_rolls([0, 1, 2]).turn(TACKLE, SPLASH)?;
    assert!(t.optional_rolls.is_empty());
    assert_eq!(t.hits.len(), 1);
    Ok(())
}

#[test]
fn optional_ranges_record_the_order_of_use() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = b
        .optional_roll_in(16, 15)
        .optional_roll_in(24, 0)
        .turn(TACKLE, SPLASH)?;
    assert_eq!(t.optional_ranges, [(24, 0), (16, 15)]);
    assert!(t.hits[0].critical);
    Ok(())
}

#[test]
fn a_required_range_has_priority_over_an_optional_range() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = b
        .optional_roll_in(24, 0)
        .roll_in(24, 23)
        .turn(TACKLE, SPLASH)?;
    assert!(t.optional_ranges.is_empty());
    assert!(!t.hits[0].critical);
    Ok(())
}

#[test]
fn an_accuracy_check_does_not_use_the_optional_value_for_a_flinch() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [HEADBUTT]), mon(SNORLAX, [SPLASH]))?;
    let t = b
        .optional_roll_in(100, 29)
        .accuracy_roll(Player, 80)
        .turn(HEADBUTT, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].roll, 80);
    assert_eq!(t.optional_ranges, [(100, 29)]);
    t.messages.assert_contains("flinched!");
    Ok(())
}

#[test]
fn an_unused_optional_range_expires_at_the_end_of_the_turn() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH, HEADBUTT]), mon(SNORLAX, [SPLASH]))?;
    let t = b.optional_roll_in(100, 29).turn(SPLASH, SPLASH)?;
    assert!(t.optional_ranges.is_empty());
    let t = b.optional_roll_in(100, 30).turn(HEADBUTT, SPLASH)?;
    assert_eq!(t.optional_ranges, [(100, 30)]);
    t.messages.assert_absent("flinched!");
    Ok(())
}
