use pc_test_suite::prelude::*;

#[test]
fn poison_removes_an_eighth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 8
    );
    Ok(())
}

#[test]
fn burn_removes_a_sixteenth_each_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Burn),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        t.before.player.max_hp / 16
    );
    Ok(())
}

#[test]
fn sleeping_user_does_not_spend_pp() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [TACKLE]).status(Status::Sleep(3)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let before = b.player().pp(TACKLE);
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().pp(TACKLE), before);
    Ok(())
}

#[test]
fn sleep_counter_expires_on_last_tick() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Sleep(1)),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
