use pc_test_suite::prelude::*;

fn attack(target: Mon) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [GLARE]), target)?;
    b.turn(GLARE, SPLASH)?;
    Ok(b)
}

#[test]
fn paralyzes_a_ground_type() -> Result<()> {
    let b = attack(mon(SANDSHREW, [SPLASH]))?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn electric_type_blocks_paralysis() -> Result<()> {
    let b = attack(mon(PIKACHU, [SPLASH]))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
