use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(KOFFING, [SPLASH]).ability(ability),
        mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE),
    )
}

#[test]
fn suppresses_intimidate_on_entry() -> Result<()> {
    let b = battle(ability::NEUTRALIZING_GAS)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn intimidate_works_without_neutralizing_gas() -> Result<()> {
    let b = battle(ability::STENCH)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}
