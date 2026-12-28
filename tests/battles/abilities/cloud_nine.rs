use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GOLDUCK, [SUNNY_DAY]).ability(ability),
        mon(BULBASAUR, [SPLASH]).ability(ability::CHLOROPHYLL),
    )
}

#[test]
fn prevents_the_chlorophyll_bonus() -> Result<()> {
    let mut b = battle(ability::CLOUD_NINE)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.effective_speed(Opponent)?, b.opponent().speed);
    Ok(())
}

#[test]
fn chlorophyll_works_without_cloud_nine() -> Result<()> {
    let mut b = battle(ability::DAMP)?;
    b.turn(SUNNY_DAY, SPLASH)?;
    assert_eq!(b.effective_speed(Opponent)?, 2 * b.opponent().speed);
    Ok(())
}
