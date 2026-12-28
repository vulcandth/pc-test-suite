use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [FOCUS_ENERGY, SLASH]),
        mon(SQUIRTLE, [SPLASH]).ability(ability),
    )
}

#[test]
fn blocks_a_guaranteed_critical_hit() -> Result<()> {
    let mut b = battle(ability::SHELL_ARMOR)?;
    b.turn(FOCUS_ENERGY, SPLASH)?;
    b.turn(SLASH, SPLASH)?;
    b.messages().assert_absent("critical hit");
    Ok(())
}

#[test]
fn same_slash_is_critical_without_the_ability() -> Result<()> {
    let mut b = battle(ability::TORRENT)?;
    b.turn(FOCUS_ENERGY, SPLASH)?;
    b.turn(SLASH, SPLASH)?;
    b.messages().assert_has("A critical hit!");
    Ok(())
}
