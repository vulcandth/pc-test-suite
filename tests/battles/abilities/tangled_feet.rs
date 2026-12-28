use pc_test_suite::prelude::*;

fn glare(ability: Ability, setup: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(PIDGEY, [SPLASH]).ability(ability),
        mon(JOLTEON, [SPLASH, CONFUSE_RAY, GLARE]),
    )?;
    b.turn(SPLASH, setup)?;
    assert_eq!(b.player().confusion_turns > 0, setup == CONFUSE_RAY);
    b.roll_in(100, 60).turn(SPLASH, GLARE)?;
    Ok(b)
}

#[test]
fn glare_misses_during_confusion() -> Result<()> {
    let b = glare(ability::TANGLED_FEET, CONFUSE_RAY)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn glare_hits_without_confusion() -> Result<()> {
    let b = glare(ability::TANGLED_FEET, SPLASH)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}

#[test]
fn glare_hits_a_confused_target_without_the_ability() -> Result<()> {
    let b = glare(ability::KEEN_EYE, CONFUSE_RAY)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
