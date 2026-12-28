use pc_test_suite::prelude::*;

#[test]
fn light_clay_extends_light_screen() -> Result<()> {
    let mut b = Battle::new(
        mon(ABRA, [LIGHT_SCREEN]).item(item::LIGHT_CLAY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(LIGHT_SCREEN, SPLASH)?;
    assert_eq!(b.player().light_screen, 7);
    Ok(())
}

#[test]
fn has_four_turns_left_without_light_clay() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [LIGHT_SCREEN]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(LIGHT_SCREEN, SPLASH)?;
    assert_eq!(b.player().light_screen, 4);
    Ok(())
}
