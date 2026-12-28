use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(GRIMER, [TACKLE]).ability(ability::POISON_TOUCH),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn contact_poisons_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Poison);
    Ok(())
}

#[test]
fn contact_does_not_poison_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 3).turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
