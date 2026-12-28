use pc_test_suite::prelude::*;

#[test]
fn ticks_after_its_first_turn() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    assert_eq!(b.player().reflect, 4);
    Ok(())
}

#[test]
fn expires_after_five_turns() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    for _ in 0..4 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().reflect, 0);
    Ok(())
}

#[test]
fn light_clay_extends_reflect() -> Result<()> {
    let mut b = Battle::new(
        mon(ABRA, [REFLECT]).item(item::LIGHT_CLAY),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(REFLECT, SPLASH)?;
    assert_eq!(b.player().reflect, 7);
    Ok(())
}

#[test]
fn remains_on_the_fourth_turn() -> Result<()> {
    let mut b = Battle::new(mon(ABRA, [REFLECT, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(REFLECT, SPLASH)?;
    for _ in 0..3 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().reflect, 1);
    Ok(())
}
