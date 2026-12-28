use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(BUTTERFREE, [HYPNOSIS]).ability(ability),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn raises_hypnosis_accuracy() -> Result<()> {
    let mut b = battle(ability::COMPOUND_EYES)?;
    b.rolls([65]).turn(HYPNOSIS, SPLASH)?;
    assert!(matches!(b.opponent().status, Status::Sleep(_)));
    Ok(())
}

#[test]
fn same_roll_misses_without_compound_eyes() -> Result<()> {
    let mut b = battle(ability::TINTED_LENS)?;
    b.rolls([65]).turn(HYPNOSIS, SPLASH)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
