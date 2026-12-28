use pc_test_suite::prelude::*;

fn attack(setup: Move, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [setup, TACKLE]), mon(SNORLAX, [SPLASH]))?;
    b.turn(setup, SPLASH)?;
    b.roll_in(24, roll).turn(TACKLE, SPLASH)?;
    Ok(b)
}

#[test]
fn raises_the_critical_hit_threshold() -> Result<()> {
    let b = attack(FOCUS_ENERGY, 11)?;
    b.messages().assert_has("A critical hit!");
    Ok(())
}

#[test]
fn roll_twelve_produces_an_ordinary_hit() -> Result<()> {
    let b = attack(FOCUS_ENERGY, 12)?;
    b.messages().assert_absent("A critical hit!");
    Ok(())
}

#[test]
fn the_same_roll_is_not_critical_without_focus_energy() -> Result<()> {
    let b = attack(SPLASH, 11)?;
    b.messages().assert_absent("A critical hit!");
    Ok(())
}
