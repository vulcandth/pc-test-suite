use pc_test_suite::prelude::*;

#[test]
fn lowers_speed_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(TOTODILE, [SCARY_FACE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SCARY_FACE, SPLASH)?;
    assert_eq!(b.opponent().stage(Speed), -2);
    Ok(())
}

#[test]
fn clear_amulet_prevents_the_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(TOTODILE, [SCARY_FACE]),
        mon(MAGIKARP, [SPLASH]).item(item::CLEAR_AMULET),
    )?;
    b.turn(SCARY_FACE, SPLASH)?;
    assert_eq!(b.opponent().stage(Speed), 0);
    Ok(())
}
