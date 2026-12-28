use pc_test_suite::prelude::*;

#[test]
fn lowers_accuracy() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [SMOKESCREEN]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SMOKESCREEN, SPLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn clear_amulet_prevents_the_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(CHARMANDER, [SMOKESCREEN]),
        mon(MAGIKARP, [SPLASH]).item(item::CLEAR_AMULET),
    )?;
    b.turn(SMOKESCREEN, SPLASH)?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}
