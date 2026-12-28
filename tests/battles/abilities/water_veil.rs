use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GOLDEEN, [SPLASH]).ability(ability),
        mon(RAICHU, [WILL_O_WISP]).ability(ability::NO_GUARD),
    )
}

#[test]
fn prevents_a_burn() -> Result<()> {
    let mut b = battle(ability::WATER_VEIL)?;
    b.turn(SPLASH, WILL_O_WISP)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

#[test]
fn will_o_wisp_burns_without_water_veil() -> Result<()> {
    let mut b = battle(ability::SWIFT_SWIM)?;
    b.turn(SPLASH, WILL_O_WISP)?;
    assert_eq!(b.player().status, Status::Burn);
    Ok(())
}
