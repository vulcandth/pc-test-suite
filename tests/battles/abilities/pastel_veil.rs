use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(PONYTA, [SPLASH]).form(form::GALARIAN).ability(ability),
        mon(BULBASAUR, [TOXIC]),
    )
}

#[test]
fn prevents_bad_poison() -> Result<()> {
    let mut b = battle(ability::PASTEL_VEIL)?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn toxic_works_without_pastel_veil() -> Result<()> {
    let mut b = battle(ability::RUN_AWAY)?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}
