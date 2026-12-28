use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(KOFFING, [TACKLE]).ability(ability::STENCH),
        mon(MACHOP, [SPLASH]).ability(ability::NO_GUARD),
    )
}

#[test]
fn contact_flinches_on_roll_nine() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(100, 9).turn(TACKLE, SPLASH)?;
    b.messages().assert_contains("flinched!");
    Ok(())
}

#[test]
fn no_flinch_on_roll_ten() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(100, 10).turn(TACKLE, SPLASH)?;
    b.messages().assert_absent("flinched!");
    Ok(())
}
