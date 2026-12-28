use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(DODRIO, [SPLASH])
            .ability(ability)
            .status(Status::Sleep(2)),
        mon(EEVEE, [SPLASH]),
    )
}

#[test]
fn wakes_with_two_sleep_turns_left() -> Result<()> {
    let mut b = battle(ability::EARLY_BIRD)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn one_sleep_turn_remains_without_early_bird() -> Result<()> {
    let mut b = battle(ability::RUN_AWAY)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Sleep(1));
    Ok(())
}
