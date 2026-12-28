use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(MACHOP, [GIGA_IMPACT]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH, PROTECT]),
    )
}

#[test]
fn a_hit_needs_a_recharge() -> Result<()> {
    let mut b = battle()?;
    b.turn(GIGA_IMPACT, SPLASH)?;
    assert!(b.player().recharging());
    Ok(())
}

#[test]
fn a_blocked_move_needs_no_recharge() -> Result<()> {
    let mut b = battle()?;
    b.turn(GIGA_IMPACT, PROTECT)?;
    assert!(!b.player().recharging());
    Ok(())
}

#[test]
fn one_turn_ends_the_recharge() -> Result<()> {
    let mut b = battle()?;
    b.turn(GIGA_IMPACT, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().recharging());
    Ok(())
}
