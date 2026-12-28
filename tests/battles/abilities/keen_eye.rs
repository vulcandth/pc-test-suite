use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(PIDGEY, [SPLASH]).ability(ability),
        mon(EEVEE, [SMOKESCREEN]),
    )
}

#[test]
fn blocks_smokescreen() -> Result<()> {
    let mut b = battle(ability::KEEN_EYE)?;
    b.turn(SPLASH, SMOKESCREEN)?;
    assert_eq!(b.player().stage(Accuracy), 0);
    Ok(())
}

#[test]
fn smokescreen_works_without_the_ability() -> Result<()> {
    let mut b = battle(ability::BIG_PECKS)?;
    b.turn(SPLASH, SMOKESCREEN)?;
    assert_eq!(b.player().stage(Accuracy), -1);
    Ok(())
}
