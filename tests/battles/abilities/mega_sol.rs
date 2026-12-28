use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(MEGANIUM, [SOLAR_BEAM]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn solar_beam_needs_no_charge_in_clear_weather() -> Result<()> {
    let mut b = battle(ability::MEGA_SOL)?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert!(!b.player().charging());
    Ok(())
}

#[test]
fn solar_beam_must_charge_without_mega_sol() -> Result<()> {
    let mut b = battle(ability::OVERGROW)?;
    b.turn(SOLAR_BEAM, SPLASH)?;
    assert!(b.player().charging());
    Ok(())
}
