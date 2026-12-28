use pc_test_suite::prelude::*;

#[test]
fn raises_defense_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(TENTACOOL, [BARRIER]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(BARRIER, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 2);
    Ok(())
}

#[test]
fn no_defense_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(TENTACOOL, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}
