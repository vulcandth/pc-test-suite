use crate::support::attacks::*;
use pc_test_suite::prelude::*;

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CUT, Physical(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CUT, Physical(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CUT)
}

#[test]
fn fairy_is_weak_to_the_steel_attack() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [CUT]).ability(ability::NO_GUARD),
        mon(CLEFAIRY, [SPLASH]),
    )?;
    b.turn(CUT, SPLASH)?;
    b.messages().assert_contains("super effective");
    Ok(())
}

#[test]
fn neutral_target_gets_no_effectiveness_message() -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [CUT]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    b.turn(CUT, SPLASH)?;
    b.messages().assert_absent("super effective");
    Ok(())
}
