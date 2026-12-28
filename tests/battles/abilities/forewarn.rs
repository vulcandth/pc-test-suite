use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(NINETALES, [SPLASH]).ability(ability),
        mon(SNORLAX, [TACKLE, HYPER_BEAM]),
    )
}

#[test]
fn reveals_the_stronger_move() -> Result<()> {
    let b = battle(ability::FOREWARN)?;
    b.messages().assert_contains("Hyper Beam");
    Ok(())
}

#[test]
fn move_is_hidden_without_forewarn() -> Result<()> {
    let b = battle(ability::FLASH_FIRE)?;
    b.messages().assert_absent("Hyper Beam");
    Ok(())
}
