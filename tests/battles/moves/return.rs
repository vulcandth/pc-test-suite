use crate::support::attacks::{Physical, check_hit};
use pc_test_suite::prelude::*;

fn hit(happiness: u8, power: u32) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [RETURN])
            .ability(ability::NO_GUARD)
            .happiness(happiness),
        mon(EEVEE, [SPLASH]),
    )?;

    check_hit(&mut b, RETURN, SPLASH, Physical(power), 1)
}

#[test]
fn maximum_power_at_full_friendship() -> Result<()> {
    hit(255, 102)
}

#[test]
fn lower_power_at_one_hundred_friendship() -> Result<()> {
    hit(100, 63)
}

// At level 100, power 1 causes 3 or 4 HP of damage against this Eevee.
// That range excludes a hit that applies only the minimum damage of 1 HP.
fn minimum_power(happiness: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [RETURN]).level(100).happiness(happiness),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.roll_in(24, 23).turn(RETURN, SPLASH)?;
    let damage = t.before.opponent.hp - t.after.opponent.hp;
    assert!(
        (3..=4).contains(&damage),
        "expected 3 or 4 HP for power 1, got {damage}"
    );
    Ok(())
}

#[test]
#[ignore = "The minimum power rule for Return needs confirmation. See docs/regressions.md."]
fn minimum_power_at_zero_friendship() -> Result<()> {
    minimum_power(0)
}

#[test]
fn minimum_power_at_two_friendship() -> Result<()> {
    minimum_power(2)
}

#[test]
fn reaches_the_cap_at_the_friendship_evolution_threshold() -> Result<()> {
    hit(160, 102)
}

#[test]
fn below_the_cap_at_one_less_friendship() -> Result<()> {
    hit(159, 101)
}
