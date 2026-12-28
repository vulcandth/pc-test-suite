use crate::support::effect_roll;
use pc_test_suite::prelude::*;

#[test]
fn thaws_its_user() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SCALD, WATER_GUN]).status(Status::Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([1]).turn(SCALD, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn water_gun_cannot_thaw_its_user() -> Result<()> {
    let mut b = Battle::new(
        mon(SQUIRTLE, [SCALD, WATER_GUN]).status(Status::Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([1]).turn(WATER_GUN, SPLASH)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}

#[test]
fn burns_on_roll_29() -> Result<()> {
    let b = effect_roll(SCALD, 29)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn no_burn_on_roll_30() -> Result<()> {
    let b = effect_roll(SCALD, 30)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
