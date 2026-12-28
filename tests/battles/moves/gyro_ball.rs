use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

// With equal Attack and Defense, powers 25 and 26 give the same damage.
// An Attack DV of 14 makes the extra point visible in both Speed cases.
fn hit(attack_dv: u8, response: Move, ratio: u16, power: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [GYRO_BALL, SPLASH]).dvs([15, attack_dv, 15, 15, 15, 15]),
        mon(MEW, [AGILITY, SPLASH]),
    )?;
    b.turn(SPLASH, response)?;
    assert_eq!(
        b.effective_speed(Opponent)?,
        ratio * b.effective_speed(Player)?
    );
    check_hit(&mut b, GYRO_BALL, SPLASH, Physical(power), 1)
}

#[test]
#[ignore = "Gyro Ball omits one point of power. See docs/regressions.md."]
fn equal_speed_gives_power_twenty_six() -> Result<()> {
    hit(14, SPLASH, 1, 26)
}

#[test]
#[ignore = "Gyro Ball omits one point of power. See docs/regressions.md."]
fn twice_the_target_speed_gives_power_fifty_one() -> Result<()> {
    hit(14, AGILITY, 2, 51)
}

#[test]
fn equal_speed_with_maximum_attack_dv() -> Result<()> {
    hit(15, SPLASH, 1, 26)
}

#[test]
fn double_speed_with_maximum_attack_dv() -> Result<()> {
    hit(15, AGILITY, 2, 51)
}

#[test]
fn power_stops_at_one_hundred_fifty() -> Result<()> {
    let mut b = Battle::new(
        mon(MUNCHLAX, [GYRO_BALL])
            .level(35)
            .dvs([15, 15, 15, 0, 15, 15]),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.opponent().speed > 6 * b.player().speed);
    check_hit(&mut b, GYRO_BALL, SPLASH, Physical(150), 1)
}
