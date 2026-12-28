use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(RAICHU, [REVERSAL]).ability(ability::NO_GUARD).level(35)
}

fn hit(user: Mon, power: u32) -> Result<()> {
    let mut b = Battle::new(user, mon(SQUIRTLE, [SPLASH]))?;

    check_hit(&mut b, REVERSAL, SPLASH, Physical(power), 1)
}

#[test]
fn maximum_power_at_one_hp() -> Result<()> {
    hit(user().hp(1), 200)
}

#[test]
fn minimum_power_at_full_hp() -> Result<()> {
    hit(user(), 20)
}
