use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability),
        mon(MAGIKARP, [SPLASH]).ability(ability::SWIFT_SWIM),
    )
}

#[test]
fn copies_the_opponents_ability_on_entry() -> Result<()> {
    let b = battle(ability::TRACE)?;
    assert_eq!(b.player().ability, ability::SWIFT_SWIM);
    Ok(())
}

#[test]
fn original_ability_remains_without_trace() -> Result<()> {
    let b = battle(ability::ANALYTIC)?;
    assert_eq!(b.player().ability, ability::ANALYTIC);
    Ok(())
}
