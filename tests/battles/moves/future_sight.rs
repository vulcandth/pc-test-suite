use pc_test_suite::prelude::*;

fn foresee() -> Result<Battle> {
    let mut b = Battle::new(
        mon(MEW, [FUTURE_SIGHT, SPLASH]).level(37),
        [mon(EEVEE, [SPLASH, PROTECT]), mon(SNORLAX, [SPLASH])],
    )?;
    b.turn(FUTURE_SIGHT, SPLASH)?;
    Ok(b)
}

#[test]
fn no_damage_on_the_first_turn() -> Result<()> {
    let b = foresee()?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn no_damage_on_the_second_turn() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn hits_at_the_end_of_the_third_turn() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert!(t.after.opponent.hp < t.before_residual.opponent.hp);
    Ok(())
}

#[test]
fn protect_does_not_stop_the_late_hit() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(SPLASH, PROTECT)?;
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn hits_the_replacement() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, switch(2))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().slot, 2);
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn spares_the_member_on_the_bench() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, switch(2))?;
    b.turn(SPLASH, SPLASH)?;
    let old = b.party(Opponent, 1)?;
    assert_eq!(old.hp, old.max_hp);
    Ok(())
}

#[test]
fn a_second_attempt_fails_before_the_hit() -> Result<()> {
    let mut b = foresee()?;
    let t = b.turn(FUTURE_SIGHT, SPLASH)?;
    t.messages.assert_has("But it failed!");
    Ok(())
}

#[test]
fn a_new_attempt_can_start_after_the_hit() -> Result<()> {
    let mut b = foresee()?;
    b.turn(SPLASH, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(FUTURE_SIGHT, SPLASH)?;
    t.messages.assert_absent("But it failed!");
    Ok(())
}
