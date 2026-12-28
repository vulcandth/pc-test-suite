use pc_test_suite::prelude::*;

#[test]
fn takes_the_user_into_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [SPLASH]))?;
    b.turn(FLY, SPLASH)?;
    assert!(b.player().airborne());
    Ok(())
}

#[test]
fn returns_the_user_to_the_ground() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [SPLASH]))?;
    b.turn(FLY, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().airborne());
    Ok(())
}

#[test]
fn tackle_misses_a_target_in_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [TACKLE]))?;
    b.turn(FLY, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn gust_hits_a_target_in_the_air() -> Result<()> {
    let mut b = Battle::new(mon(PIDGEOT, [FLY]), mon(EEVEE, [GUST]))?;
    b.turn(FLY, GUST)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
