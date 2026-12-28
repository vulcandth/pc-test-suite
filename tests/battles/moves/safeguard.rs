use pc_test_suite::prelude::*;

#[test]
fn prevents_poison() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SAFEGUARD]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SAFEGUARD, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn toxic_works_without_safeguard() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [SAFEGUARD, SPLASH]), mon(BULBASAUR, [TOXIC]))?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}
