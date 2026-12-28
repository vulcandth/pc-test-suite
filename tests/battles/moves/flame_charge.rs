use pc_test_suite::prelude::*;

fn attack(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(NIDOKING, [FLAME_CHARGE]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(FLAME_CHARGE, SPLASH)?;
    Ok(b)
}

#[test]
fn a_hit_raises_speed() -> Result<()> {
    let b = attack(ability::POISON_POINT)?;
    assert_eq!(b.player().stage(Speed), 1);
    Ok(())
}

#[test]
fn sheer_force_prevents_the_speed_boost() -> Result<()> {
    let b = attack(ability::SHEER_FORCE)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
