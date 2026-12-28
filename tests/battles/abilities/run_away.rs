use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [SPLASH]).ability(ability),
            mon(MAGIKARP, [SPLASH]),
        ],
        mon(DIGLETT, [SPLASH]).ability(ability::ARENA_TRAP),
    )
}

#[test]
fn permits_a_switch_despite_arena_trap() -> Result<()> {
    let b = battle(ability::RUN_AWAY)?;
    b.check_action(Player, switch(2))?;
    Ok(())
}

#[test]
fn arena_trap_blocks_a_switch_without_run_away() -> Result<()> {
    let b = battle(ability::ADAPTABILITY)?;
    let err = b.check_action(Player, switch(2)).unwrap_err();
    assert!(err.to_string().contains("trapped"));
    Ok(())
}
