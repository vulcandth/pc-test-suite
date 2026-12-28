use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn tremor(roll: u8, power: u32, level: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [MAGNITUDE]).ability(ability::NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    b.rolls([roll]);
    check_hit(&mut b, MAGNITUDE, SPLASH, Physical(power), 1)?;
    b.messages().assert_contains(&format!("Magnitude {level}"));
    Ok(())
}

#[test]
fn magnitude_4() -> Result<()> {
    tremor(0, 10, 4)
}

#[test]
fn magnitude_5() -> Result<()> {
    tremor(25, 30, 5)
}

#[test]
fn magnitude_6() -> Result<()> {
    tremor(64, 50, 6)
}

#[test]
fn magnitude_7() -> Result<()> {
    tremor(128, 70, 7)
}

#[test]
fn magnitude_8() -> Result<()> {
    tremor(190, 90, 8)
}

#[test]
fn magnitude_9() -> Result<()> {
    tremor(230, 110, 9)
}

#[test]
fn magnitude_10() -> Result<()> {
    tremor(255, 150, 10)
}
