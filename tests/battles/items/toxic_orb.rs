use pc_test_suite::prelude::*;

#[test]
fn badly_poisons_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::TOXIC_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}

#[test]
fn cannot_poison_poison_types() -> Result<()> {
    let mut b = Battle::new(
        mon(ZUBAT, [SPLASH]).item(item::TOXIC_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
