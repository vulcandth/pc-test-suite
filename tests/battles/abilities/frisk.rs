use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(STANTLER, [SPLASH]).ability(ability),
        mon(SNORLAX, [SPLASH]).item(item::LEFTOVERS),
    )
}

#[test]
fn names_the_opponents_item() -> Result<()> {
    let b = battle(ability::FRISK)?;
    b.messages().assert_contains("Leftovers");
    Ok(())
}

#[test]
fn item_is_hidden_without_frisk() -> Result<()> {
    let b = battle(ability::SAP_SIPPER)?;
    b.messages().assert_absent("Leftovers");
    Ok(())
}
