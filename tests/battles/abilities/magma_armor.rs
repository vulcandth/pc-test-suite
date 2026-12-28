use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SLUGMA, [SPLASH])
            .ability(ability)
            .status(Status::Freeze),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn cures_freeze_on_entry() -> Result<()> {
    let b = battle(ability::MAGMA_ARMOR)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn freeze_remains_without_magma_armor() -> Result<()> {
    let b = battle(ability::WEAK_ARMOR)?;
    assert_eq!(b.player().status, Status::Freeze);
    Ok(())
}
