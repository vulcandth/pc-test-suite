use pc_test_suite::prelude::*;

fn rage(action: Move, response: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(RAICHU, [action]), mon(EEVEE, [response]))?;
    b.turn(action, response)?;
    Ok(b)
}

#[test]
fn a_direct_hit_raises_attack() -> Result<()> {
    let b = rage(RAGE, TACKLE)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn no_boost_without_a_hit() -> Result<()> {
    let b = rage(RAGE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn no_boost_without_rage() -> Result<()> {
    let b = rage(TACKLE, TACKLE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn a_different_move_ends_rage() -> Result<()> {
    let mut b = Battle::new(mon(RAICHU, [RAGE, SPLASH]), mon(EEVEE, [SPLASH, TACKLE]))?;
    b.turn(RAGE, SPLASH)?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
