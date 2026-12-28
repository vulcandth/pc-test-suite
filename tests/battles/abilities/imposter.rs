use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DITTO, [TRANSFORM]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn transforms_on_entry() -> Result<()> {
    let b = battle(ability::IMPOSTER)?;
    assert!(b.player().transformed());
    Ok(())
}

#[test]
fn ditto_waits_for_a_move_without_imposter() -> Result<()> {
    let b = battle(ability::LIMBER)?;
    assert!(!b.player().transformed());
    Ok(())
}
