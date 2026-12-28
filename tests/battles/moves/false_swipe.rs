use pc_test_suite::prelude::*;

#[test]
fn leaves_one_hp() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [FALSE_SWIPE]), mon(MAGIKARP, [SPLASH]).hp(3))?;
    b.turn(FALSE_SWIPE, SPLASH)?;
    assert_eq!(b.opponent().hp, 1);
    Ok(())
}

#[test]
fn an_ordinary_attack_can_knock_out_the_target() -> Result<()> {
    let mut b = Battle::new(mon(SCYTHER, [TACKLE]), mon(MAGIKARP, [SPLASH]).hp(3))?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, 0);
    Ok(())
}
