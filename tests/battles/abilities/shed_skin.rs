use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EKANS, [SPLASH])
            .ability(ability::SHED_SKIN)
            .status(Status::Burn),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn cures_burn_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn burn_remains_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 3).turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}
