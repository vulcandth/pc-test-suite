use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(SMEARGLE, [SPLASH]).ability(ability),
        mon(GASTLY, [CONFUSE_RAY]),
    )
}

#[test]
fn prevents_confusion() -> Result<()> {
    let mut b = battle(ability::OWN_TEMPO)?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(!b.player().confused());
    Ok(())
}

#[test]
fn confuse_ray_works_without_own_tempo() -> Result<()> {
    let mut b = battle(ability::TECHNICIAN)?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    Ok(())
}
