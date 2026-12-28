use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(CHIKORITA, [SUNNY_DAY]).ability(ability),
        mon(SNORLAX, [GLARE]),
    )
}

#[test]
fn prevents_paralysis_in_sun() -> Result<()> {
    let mut b = battle(ability::LEAF_GUARD)?;
    b.turn(SUNNY_DAY, GLARE)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn paralysis_in_sun_without_leaf_guard() -> Result<()> {
    let mut b = battle(ability::OVERGROW)?;
    b.turn(SUNNY_DAY, GLARE)?;
    assert_eq!(b.player().status, Status::Paralysis);
    Ok(())
}
