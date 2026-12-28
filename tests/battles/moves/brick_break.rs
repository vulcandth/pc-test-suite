use pc_test_suite::prelude::*;

fn screen(setup: Move, attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [SPLASH, attack]).level(35),
        mon(EEVEE, [setup, SPLASH]),
    )?;
    b.turn(SPLASH, setup)?;
    assert!(b.opponent().reflect > 0 || b.opponent().light_screen > 0);
    b.turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

#[test]
fn removes_reflect() -> Result<()> {
    let b = screen(REFLECT, BRICK_BREAK)?;
    assert_eq!(b.opponent().reflect, 0);
    Ok(())
}

#[test]
fn tackle_preserves_reflect() -> Result<()> {
    let b = screen(REFLECT, TACKLE)?;
    assert_eq!(b.opponent().reflect, 3);
    Ok(())
}

#[test]
fn removes_light_screen() -> Result<()> {
    let b = screen(LIGHT_SCREEN, BRICK_BREAK)?;
    assert_eq!(b.opponent().light_screen, 0);
    Ok(())
}

#[test]
fn tackle_preserves_light_screen() -> Result<()> {
    let b = screen(LIGHT_SCREEN, TACKLE)?;
    assert_eq!(b.opponent().light_screen, 3);
    Ok(())
}
