use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GRIMER, [TOXIC]).form(form::ALOLAN).ability(ability),
        mon(MAGNEMITE, [SPLASH]),
    )
}

#[test]
fn poisons_steel_types() -> Result<()> {
    let mut b = battle(ability::CORROSION)?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Toxic);
    Ok(())
}

#[test]
fn steel_type_blocks_toxic_without_corrosion() -> Result<()> {
    let mut b = battle(ability::GLUTTONY)?;
    b.turn(TOXIC, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
