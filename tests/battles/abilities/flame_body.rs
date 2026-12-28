use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [TACKLE]),
        mon(MAGMAR, [SPLASH]).ability(ability::FLAME_BODY),
    )
}

#[test]
fn burns_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}

#[test]
fn no_status_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 3).turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}
