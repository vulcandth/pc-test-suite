use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(DIGLETT, [SPLASH]).ability(ability),
    )
}

#[test]
fn prevents_a_switch() -> Result<()> {
    let b = battle(ability::ARENA_TRAP)?;
    let err = b.check_action(Player, switch(2)).unwrap_err();
    assert!(err.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn switch_is_valid_without_the_ability() -> Result<()> {
    let b = battle(ability::SAND_FORCE)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

#[test]
fn exempt_target_can_switch() -> Result<()> {
    let b = Battle::new(
        [mon(PIDGEY, [SPLASH]), mon(MAGIKARP, [SPLASH])],
        mon(DIGLETT, [SPLASH]).ability(ability::ARENA_TRAP),
    )?;
    b.check_action(Player, switch(2))?;
    Ok(())
}
