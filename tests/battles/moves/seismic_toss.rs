use pc_test_suite::prelude::*;

#[test]
fn deals_the_users_level() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [SEISMIC_TOSS]).level(37),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(SEISMIC_TOSS, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 37);
    Ok(())
}

#[test]
fn ghost_takes_no_level_damage() -> Result<()> {
    let mut b = Battle::new(mon(MACHOP, [SEISMIC_TOSS]).level(37), mon(GASTLY, [SPLASH]))?;
    b.turn(SEISMIC_TOSS, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
