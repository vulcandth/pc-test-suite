use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(GENGAR, [SPLASH]).ability(ability),
    )
}

#[test]
fn prevents_a_switch() -> Result<()> {
    let b = battle(ability::SHADOW_TAG)?;
    let err = b.check_action(Player, switch(2)).unwrap_err();
    assert!(err.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn switch_is_valid_without_the_ability() -> Result<()> {
    let b = battle(ability::LEVITATE)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

#[test]
fn exempt_target_can_switch() -> Result<()> {
    let b = Battle::new(
        [mon(GASTLY, [SPLASH]), mon(MAGIKARP, [SPLASH])],
        mon(GENGAR, [SPLASH]).ability(ability::SHADOW_TAG),
    )?;
    b.check_action(Player, switch(2))?;
    Ok(())
}
