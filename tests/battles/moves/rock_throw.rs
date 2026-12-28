use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ROCK_THROW, Physical(50), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ROCK_THROW, Physical(50), 0)
}

#[test]
fn hits_on_roll_89() -> Result<()> {
    check_accuracy(ROCK_THROW, 89, true)
}

#[test]
fn misses_on_roll_90() -> Result<()> {
    check_accuracy(ROCK_THROW, 90, false)
}

#[test]
fn flying_is_weak_to_the_rock_attack() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [ROCK_THROW]).ability(ability::NO_GUARD),
        mon(PIDGEY, [SPLASH]),
    )?;
    b.turn(ROCK_THROW, SPLASH)?;
    b.messages().assert_contains("super effective");
    Ok(())
}

#[test]
fn neutral_target_gets_no_effectiveness_message() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [ROCK_THROW]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(ROCK_THROW, SPLASH)?;
    b.messages().assert_absent("super effective");
    Ok(())
}
