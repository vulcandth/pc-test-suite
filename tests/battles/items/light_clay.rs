use pc_test_suite::prelude::*;

fn screen(held: pc_test_suite::Item, action: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [action]).item(held), mon(MAGIKARP, [SPLASH]))?;
    b.turn(action, SPLASH)?;
    Ok(b)
}
#[test]
fn extends_reflect() -> Result<()> {
    let b = screen(item::LIGHT_CLAY, REFLECT)?;
    assert_eq!(b.player().reflect, 7);
    Ok(())
}

#[test]
fn extends_light_screen() -> Result<()> {
    let b = screen(item::LIGHT_CLAY, LIGHT_SCREEN)?;
    assert_eq!(b.player().light_screen, 7);
    Ok(())
}

#[test]
fn reflect_has_four_turns_left_without_clay() -> Result<()> {
    let b = screen(item::NO_ITEM, REFLECT)?;
    assert_eq!(b.player().reflect, 4);
    Ok(())
}

#[test]
fn light_screen_has_four_turns_left_without_clay() -> Result<()> {
    let b = screen(item::NO_ITEM, LIGHT_SCREEN)?;
    assert_eq!(b.player().light_screen, 4);
    Ok(())
}

#[test]
fn does_not_extend_safeguard() -> Result<()> {
    let b = screen(item::LIGHT_CLAY, SAFEGUARD)?;
    assert_eq!(b.player().safeguard, 4);
    Ok(())
}
