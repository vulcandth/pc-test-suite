use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(AIPOM, [ICICLE_SPEAR]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn icicle_spear_hits_five_times() -> Result<()> {
    let mut b = battle(ability::SKILL_LINK)?;
    b.turn(ICICLE_SPEAR, SPLASH)?;
    b.messages().assert_contains("5 times!");
    Ok(())
}

#[test]
fn without_skill_link_a_low_roll_gives_two_hits() -> Result<()> {
    let mut b = battle(ability::PICKUP)?;
    b.roll_in(6, 0).turn(ICICLE_SPEAR, SPLASH)?;
    b.messages().assert_contains("2 times!");
    Ok(())
}
