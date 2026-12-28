use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SNORLAX, [SPLASH]).ability(ability),
        mon(BULBASAUR, [TOXIC]),
    )
}

#[test]
fn prevents_toxic() -> Result<()> {
    let mut b = battle(ability::IMMUNITY)?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn toxic_works_without_immunity() -> Result<()> {
    let mut b = battle(ability::THICK_FAT)?;
    b.turn(SPLASH, TOXIC)?;
    assert_eq!(b.player().status, Status::Toxic);
    Ok(())
}
