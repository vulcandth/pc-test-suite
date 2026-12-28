use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn equal_stats(response: Move, power: u32) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [GYRO_BALL, SPLASH]), mon(MEW, [AGILITY, SPLASH]))?;
    assert_eq!(b.player().speed, b.opponent().speed);
    b.turn(SPLASH, response)?;
    check_hit(&mut b, GYRO_BALL, SPLASH, Physical(power), 1)
}

#[test]
fn power_twenty_five_at_equal_speed() -> Result<()> {
    equal_stats(SPLASH, 25)
}

#[test]
fn twice_the_target_speed_doubles_power() -> Result<()> {
    equal_stats(AGILITY, 50)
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
