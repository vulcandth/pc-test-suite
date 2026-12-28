use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(MURKROW, [TACKLE]).ability(ability::SUPER_LUCK),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn critical_hit_on_roll_two() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(24, 2).turn(TACKLE, SPLASH)?;
    b.messages().assert_has("A critical hit!");
    Ok(())
}

#[test]
fn ordinary_hit_on_roll_three() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(24, 3).turn(TACKLE, SPLASH)?;
    b.messages().assert_absent("critical hit");
    Ok(())
}
