use pc_test_suite::prelude::*;

fn attack(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [SPORE]), target)?;
    b.turn(SPORE, SPLASH)?;
    Ok(b)
}

#[test]
fn puts_a_normal_type_to_sleep() -> Result<()> {
    let b = attack(mon(EEVEE, [SPLASH]))?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn grass_type_rejects_the_powder() -> Result<()> {
    let b = attack(mon(CHIKORITA, [SPLASH]))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
