use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn paralyzes_on_roll_74() -> Result<()> {
    let b = status_roll(STUN_SPORE, 74)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn no_paralysis_on_roll_75() -> Result<()> {
    let b = status_roll(STUN_SPORE, 75)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn a_grass_type_ignores_the_powder() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [STUN_SPORE]).ability(ability::NO_GUARD),
        mon(CHIKORITA, [SPLASH]),
    )?;
    b.turn(STUN_SPORE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
