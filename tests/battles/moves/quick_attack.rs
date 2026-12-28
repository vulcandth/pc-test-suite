use pc_test_suite::prelude::*;

#[test]
fn beats_higher_speed() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [QUICK_ATTACK]), mon(PIKACHU, [SPLASH]))?;
    assert_eq!(b.turn(QUICK_ATTACK, SPLASH)?.first, Player);
    Ok(())
}

#[test]
fn the_faster_target_acts_first_without_priority() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [TACKLE]), mon(PIKACHU, [SPLASH]))?;
    assert_eq!(b.turn(TACKLE, SPLASH)?.first, Opponent);
    Ok(())
}
