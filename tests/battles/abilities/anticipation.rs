use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [SPLASH]).ability(ability),
        mon(SNORLAX, [KARATE_CHOP]),
    )
}

#[test]
fn detects_a_super_effective_move() -> Result<()> {
    let b = battle(ability::ANTICIPATION)?;
    b.messages().assert_contains("shuddered!");
    Ok(())
}

#[test]
fn no_warning_without_anticipation() -> Result<()> {
    let b = battle(ability::ADAPTABILITY)?;
    b.messages().assert_absent("shuddered");
    Ok(())
}
