use pc_test_suite::prelude::*;

#[test]
fn prevents_direct_damage() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [PROTECT]), mon(EEVEE, [TACKLE]))?;
    b.turn(PROTECT, TACKLE)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn tackle_damages_an_unprotected_target() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [SPLASH]), mon(EEVEE, [TACKLE]))?;
    b.turn(SPLASH, TACKLE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
