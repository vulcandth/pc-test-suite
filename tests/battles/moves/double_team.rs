use pc_test_suite::prelude::*;

#[test]
fn raises_evasion() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [DOUBLE_TEAM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(DOUBLE_TEAM, SPLASH)?;
    assert_eq!(b.player().stage(Evasion), 1);
    Ok(())
}

#[test]
fn no_evasion_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Evasion), 0);
    Ok(())
}
