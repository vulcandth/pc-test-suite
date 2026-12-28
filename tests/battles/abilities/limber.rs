use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(HITMONLEE, [SPLASH]).ability(ability),
        mon(EEVEE, [GLARE]),
    )
}

#[test]
fn prevents_paralysis() -> Result<()> {
    let mut b = battle(ability::LIMBER)?;
    b.turn(SPLASH, GLARE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn glare_paralyzes_without_limber() -> Result<()> {
    let mut b = battle(ability::RECKLESS)?;
    b.turn(SPLASH, GLARE)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
