use pc_test_suite::prelude::*;

#[test]
fn deals_twenty_hp() -> Result<()> {
    let user = mon(MACHOP, [SONIC_BOOM]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(SQUIRTLE, [SPLASH]))?;
    let t = b.turn(SONIC_BOOM, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 20);
    Ok(())
}

#[test]
fn ghost_takes_no_fixed_damage() -> Result<()> {
    let user = mon(MACHOP, [SONIC_BOOM]).ability(ability::NO_GUARD);
    let mut b = Battle::new(user, mon(GASTLY, [SPLASH]))?;
    b.turn(SONIC_BOOM, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
