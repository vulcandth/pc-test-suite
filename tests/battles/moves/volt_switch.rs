use pc_test_suite::prelude::*;

#[test]
fn can_change_the_active_member() -> Result<()> {
    let mut b = Battle::new(
        [mon(PIKACHU, [VOLT_SWITCH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(VOLT_SWITCH, SPLASH)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn ground_immunity_prevents_the_volt_switch_replacement() -> Result<()> {
    let mut b = Battle::new(
        [mon(PIKACHU, [VOLT_SWITCH]), mon(EEVEE, [SPLASH])],
        mon(SANDSHREW, [SPLASH]),
    )?;
    b.turn(VOLT_SWITCH, SPLASH)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn volt_absorb_prevents_the_volt_switch_replacement() -> Result<()> {
    let mut b = Battle::new(
        [mon(PIKACHU, [VOLT_SWITCH]), mon(EEVEE, [SPLASH])],
        mon(JOLTEON, [SPLASH]).ability(ability::VOLT_ABSORB),
    )?;
    b.turn(VOLT_SWITCH, SPLASH)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}
