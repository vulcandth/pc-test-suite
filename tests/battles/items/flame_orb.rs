use pc_test_suite::prelude::*;

#[test]
fn burns_holder() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).item(item::FLAME_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn cannot_burn_fire_types() -> Result<()> {
    let mut b = Battle::new(
        mon(CHARMANDER, [SPLASH]).item(item::FLAME_ORB),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
