use pc_test_suite::prelude::*;

#[test]
fn raises_speed_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [AGILITY]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(AGILITY, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 2);
    Ok(())
}

#[test]
fn no_speed_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(Speed), 0);
    Ok(())
}
