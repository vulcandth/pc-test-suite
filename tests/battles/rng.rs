use pc_test_suite::prelude::*;

#[test]
fn thunder_wave_hits_on_roll_89() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([89]).turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn thunder_wave_misses_on_roll_90() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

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
