use pc_test_suite::prelude::*;

#[test]
fn removes_boosts() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(SQUIRTLE, [HAZE]))?;
    b.turn(SWORDS_DANCE, HAZE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_attack_boost_stays_without_haze() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [SWORDS_DANCE]), mon(SQUIRTLE, [SPLASH]))?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}
