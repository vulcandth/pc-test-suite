use pc_test_suite::prelude::*;

#[test]
fn applies_bad_poison() -> Result<()> {
    let mut b = Battle::new(mon(BULBASAUR, [TOXIC]), mon(EEVEE, [SPLASH]))?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Toxic);
    Ok(())
}

#[test]
fn second_tick_doubles_the_first() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Toxic),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let first = b.turn(SPLASH, SPLASH)?;
    let second = b.turn(SPLASH, SPLASH)?;
    let initial_loss = first.before.player.hp - first.after.player.hp;
    assert_eq!(
        second.before.player.hp - second.after.player.hp,
        initial_loss * 2
    );
    Ok(())
}

#[test]
fn poison_cannot_replace_burn() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [TOXIC]),
        mon(EEVEE, [SPLASH]).status(Status::Burn),
    )?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}
