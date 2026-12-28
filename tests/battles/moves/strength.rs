use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(STRENGTH, Physical(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(STRENGTH, Physical(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(STRENGTH)
}

#[test]
fn normal_is_weak_to_the_fighting_attack() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [STRENGTH]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(STRENGTH, SPLASH)?;
    b.messages().assert_contains("super effective");
    Ok(())
}

#[test]
fn neutral_target_gets_no_effectiveness_message() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [STRENGTH]).ability(ability::NO_GUARD),
        mon(SQUIRTLE, [SPLASH]),
    )?;
    b.turn(STRENGTH, SPLASH)?;
    b.messages().assert_absent("super effective");
    Ok(())
}
