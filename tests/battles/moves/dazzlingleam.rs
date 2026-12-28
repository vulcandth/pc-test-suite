use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DAZZLINGLEAM, Special(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DAZZLINGLEAM, Special(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DAZZLINGLEAM)
}

#[test]
fn dragon_is_weak_to_the_fairy_attack() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [DAZZLINGLEAM]).ability(ability::NO_GUARD),
        mon(DRATINI, [SPLASH]),
    )?;
    b.turn(DAZZLINGLEAM, SPLASH)?;
    b.messages().assert_contains("super effective");
    Ok(())
}

#[test]
fn neutral_target_gets_no_effectiveness_message() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [DAZZLINGLEAM]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(DAZZLINGLEAM, SPLASH)?;
    b.messages().assert_absent("super effective");
    Ok(())
}
