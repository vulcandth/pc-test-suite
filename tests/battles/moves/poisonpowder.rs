use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn poisons_on_roll_74() -> Result<()> {
    let b = status_roll(POISONPOWDER, 74)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn no_poison_on_roll_75() -> Result<()> {
    let b = status_roll(POISONPOWDER, 75)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn a_grass_type_ignores_the_powder() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [POISONPOWDER]).ability(ability::NO_GUARD),
        mon(CHIKORITA, [SPLASH]),
    )?;
    b.turn(POISONPOWDER, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
