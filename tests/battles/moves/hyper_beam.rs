use pc_test_suite::prelude::*;

#[test]
fn requires_recharge() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    assert!(b.player().recharging());
    Ok(())
}

#[test]
fn recharge_turn_deals_no_damage() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    let t = b.turn(Continue, SPLASH)?;
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}

#[test]
fn recharge_ends_after_one_turn() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [HYPER_BEAM]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.turn(HYPER_BEAM, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().recharging());
    Ok(())
}
