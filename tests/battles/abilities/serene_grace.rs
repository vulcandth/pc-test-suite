use pc_test_suite::prelude::*;

fn battle() -> Result<Battle> {
    Battle::new(
        mon(SYLVEON, [BITE]).ability(ability::SERENE_GRACE),
        mon(MACHOP, [SPLASH]).ability(ability::NO_GUARD),
    )
}

#[test]
fn doubled_chance_allows_roll_59() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(100, 59).turn(BITE, SPLASH)?;
    b.messages().assert_contains("flinched!");
    Ok(())
}

#[test]
fn roll_60_prevents_a_flinch() -> Result<()> {
    let mut b = battle()?;
    b.roll_in(100, 60).turn(BITE, SPLASH)?;
    b.messages().assert_absent("flinched!");
    Ok(())
}
