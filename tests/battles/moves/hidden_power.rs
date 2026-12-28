use crate::support::attacks::{Special, check_hit};
use pc_test_suite::prelude::*;

fn power(dvs: [u8; 6]) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [HIDDEN_POWER])
            .dvs(dvs)
            .ability(ability::NO_GUARD),
        mon(GASTLY, [SPLASH]),
    )?;
    b.turn(HIDDEN_POWER, SPLASH)?;
    Ok(b)
}

#[test]
fn all_odd_dvs_select_fairy() -> Result<()> {
    let b = power([15; 6])?;
    assert_eq!(
        b.emulator().byte("wPlayerMoveStructType")?,
        types::FAIRY.id()
    );
    Ok(())
}

#[test]
fn all_even_dvs_select_fighting() -> Result<()> {
    let b = power([14; 6])?;
    assert_eq!(
        b.emulator().byte("wPlayerMoveStructType")?,
        types::FIGHTING.id()
    );
    Ok(())
}

#[test]
fn the_fighting_variant_cannot_hit_a_ghost() -> Result<()> {
    let b = power([14; 6])?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn the_fairy_variant_can_hit_a_ghost() -> Result<()> {
    let b = power([15; 6])?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

fn neutral(dv: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [HIDDEN_POWER])
            .dvs([dv; 6])
            .ability(ability::NO_GUARD),
        mon(SQUIRTLE, [SPLASH]),
    )?;
    check_hit(&mut b, HIDDEN_POWER, SPLASH, Special(70), 1)
}
#[test]
fn power_seventy_with_maximum_dvs() -> Result<()> {
    neutral(15)
}

#[test]
fn power_seventy_with_minimum_dvs() -> Result<()> {
    neutral(0)
}
