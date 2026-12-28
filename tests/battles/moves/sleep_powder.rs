use crate::support::moves::status_roll;
use pc_test_suite::prelude::*;

#[test]
fn puts_the_target_to_sleep_on_roll_74() -> Result<()> {
    let b = status_roll(SLEEP_POWDER, 74)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn no_sleep_on_roll_75() -> Result<()> {
    let b = status_roll(SLEEP_POWDER, 75)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn a_grass_type_ignores_the_powder() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [SLEEP_POWDER]).ability(ability::NO_GUARD),
        mon(CHIKORITA, [SPLASH]),
    )?;
    b.turn(SLEEP_POWDER, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
