use pc_test_suite::prelude::*;

fn attack(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(SNORLAX, [CONFUSE_RAY]),
        mon(SMEARGLE, [SPLASH]).ability(ability),
    )?;
    b.turn(CONFUSE_RAY, SPLASH)?;
    Ok(b)
}

#[test]
fn confuses_the_target() -> Result<()> {
    let b = attack(ability::TECHNICIAN)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn own_tempo_prevents_confusion() -> Result<()> {
    let b = attack(ability::OWN_TEMPO)?;
    assert!(!b.opponent().confused());
    Ok(())
}
