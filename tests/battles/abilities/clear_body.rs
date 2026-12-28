use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GYARADOS, [SPLASH]),
        mon(TENTACOOL, [SPLASH]).ability(ability),
    )
}

#[test]
fn blocks_intimidate() -> Result<()> {
    let b = battle(ability::CLEAR_BODY)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}

#[test]
fn intimidate_works_without_clear_body() -> Result<()> {
    let b = battle(ability::LIQUID_OOZE)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}
