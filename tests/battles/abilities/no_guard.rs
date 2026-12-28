use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(RAICHU, [HYPNOSIS]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn makes_hypnosis_hit() -> Result<()> {
    let mut b = battle(ability::NO_GUARD)?;
    b.rolls([85]).turn(HYPNOSIS, SPLASH)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn hypnosis_misses_on_the_same_roll_without_no_guard() -> Result<()> {
    let mut b = battle(ability::STATIC)?;
    b.rolls([85]).turn(HYPNOSIS, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
