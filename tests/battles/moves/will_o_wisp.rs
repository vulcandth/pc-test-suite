use pc_test_suite::prelude::*;

#[test]
fn applies_burn() -> Result<()> {
    let user = mon(MACHOP, [WILL_O_WISP]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(EEVEE, [SPLASH]))?;
    b.turn(WILL_O_WISP, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn a_fire_type_cannot_burn() -> Result<()> {
    let user = mon(MACHOP, [WILL_O_WISP]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(CHARMANDER, [SPLASH]))?;
    b.turn(WILL_O_WISP, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
