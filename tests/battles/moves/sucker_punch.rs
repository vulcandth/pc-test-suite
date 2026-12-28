use pc_test_suite::prelude::*;

fn attack(response: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [SUCKER_PUNCH]), mon(JOLTEON, [response]))?;
    b.turn(SUCKER_PUNCH, response)?;
    Ok(b)
}

#[test]
fn hits_before_an_attack() -> Result<()> {
    let b = attack(TACKLE)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn fails_against_a_status_move() -> Result<()> {
    let b = attack(SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn fails_after_the_target_has_attacked() -> Result<()> {
    let b = attack(EXTREMESPEED)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
