use pc_test_suite::prelude::*;

fn roar(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(EEVEE, [ROAR]),
        [
            mon(OCTILLERY, [SPLASH]).ability(ability),
            mon(MAGIKARP, [SPLASH]),
        ],
    )?;
    b.turn(ROAR, SPLASH)?;
    Ok(b)
}

#[test]
fn forces_the_target_to_switch() -> Result<()> {
    let b = roar(ability::SNIPER)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(())
}

#[test]
fn suction_cups_prevents_a_forced_switch() -> Result<()> {
    let b = roar(ability::SUCTION_CUPS)?;
    assert_eq!(b.opponent().slot, 1);
    Ok(())
}
