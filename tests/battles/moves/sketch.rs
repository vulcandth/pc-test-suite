use pc_test_suite::prelude::*;

#[test]
fn replaces_sketch_with_the_last_move() -> Result<()> {
    let mut b = Battle::new(mon(SMEARGLE, [SKETCH]), mon(JOLTEON, [GROWL]))?;
    b.turn(SKETCH, GROWL)?;
    assert_eq!(b.player().moves[0], GROWL);
    Ok(())
}

#[test]
fn fails_before_the_first_opponent_move() -> Result<()> {
    let mut b = Battle::new(mon(SMEARGLE, [SKETCH]), mon(SNORLAX, [GROWL]))?;
    b.turn(SKETCH, GROWL)?;
    assert_eq!(b.player().moves[0], SKETCH);
    Ok(())
}
