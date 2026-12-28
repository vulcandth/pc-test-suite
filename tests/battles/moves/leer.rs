use pc_test_suite::prelude::*;

#[test]
fn lowers_defense() -> Result<()> {
    let mut b = Battle::new(mon(EKANS, [LEER]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(LEER, SPLASH)?;
    assert_eq!(b.opponent().stage(Defense), -1);
    Ok(())
}

#[test]
fn clear_amulet_prevents_the_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EKANS, [LEER]),
        mon(MAGIKARP, [SPLASH]).item(item::CLEAR_AMULET),
    )?;
    b.turn(LEER, SPLASH)?;
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}
