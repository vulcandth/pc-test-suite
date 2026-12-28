use pc_test_suite::prelude::*;

#[test]
fn raises_special_defense_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(SLOWPOKE, [AMNESIA]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(AMNESIA, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 2);
    Ok(())
}

#[test]
fn no_special_defense_boost_without_the_move() -> Result<()> {
    let mut b = Battle::new(mon(SLOWPOKE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().stage(SpDefense), 0);
    Ok(())
}
