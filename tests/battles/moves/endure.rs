use pc_test_suite::prelude::*;

#[test]
fn prevents_a_knockout() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [ENDURE]).hp(3), mon(SNORLAX, [TACKLE]))?;
    b.turn(ENDURE, TACKLE)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

#[test]
fn the_same_hit_is_lethal_without_endure() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]).hp(3), mon(SNORLAX, [TACKLE]))?;
    b.turn(SPLASH, TACKLE)?;
    assert_eq!(b.player().hp, 0);
    Ok(())
}
