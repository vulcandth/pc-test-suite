use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(STARYU, [SPLASH]).ability(ability),
        mon(SNORLAX, [SMOKESCREEN]),
    )
}

#[test]
fn prevents_an_accuracy_drop() -> Result<()> {
    let mut b = battle(ability::ILLUMINATE)?;
    b.turn(SPLASH, SMOKESCREEN)?;
    assert_eq!(b.player().stage(Accuracy), 0);
    Ok(())
}

#[test]
fn smokescreen_lowers_accuracy_without_illuminate() -> Result<()> {
    let mut b = battle(ability::NATURAL_CURE)?;
    b.turn(SPLASH, SMOKESCREEN)?;
    assert_eq!(b.player().stage(Accuracy), -1);
    Ok(())
}
