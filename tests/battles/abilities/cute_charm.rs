use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [TACKLE]),
        mon(CLEFAIRY, [SPLASH])
            .ability(ability::CUTE_CHARM)
            .female(true),
    )
}

#[test]
fn attracts_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 2).turn(TACKLE, SPLASH)?;
    assert!(b.player().attracted());
    Ok(())
}

#[test]
fn no_attraction_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(10, 3).turn(TACKLE, SPLASH)?;
    assert!(!b.player().attracted());
    Ok(())
}
