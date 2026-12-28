use pc_test_suite::prelude::*;

#[test]
fn raises_defense_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [DEFENSE_CURL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(DEFENSE_CURL, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 1);
    Ok(())
}

#[test]
fn no_defense_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}
