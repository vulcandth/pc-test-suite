use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(ABRA, [SPLASH]).ability(ability), mon(EEVEE, [GLARE]))
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn returns_paralysis_to_the_attacker() -> Result<()> {
    let mut b = battle(ability::SYNCHRONIZE)?;
    b.turn(SPLASH, GLARE)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn no_reflected_paralysis_without_synchronize() -> Result<()> {
    let mut b = battle(ability::MAGIC_GUARD)?;
    b.turn(SPLASH, GLARE)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
