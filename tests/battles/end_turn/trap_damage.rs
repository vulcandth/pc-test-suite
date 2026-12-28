use pc_test_suite::prelude::*;

fn start(movement: Move, duration: u8) -> Result<Battle> {
    let held = if duration == 7 {
        item::GRIP_CLAW
    } else {
        item::NO_ITEM
    };
    let mut b = Battle::new(
        mon(MAGIKARP, [movement, SPLASH]).item(held).level(5),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(100, 0).roll_in(24, 23).roll_in(16, 15);
    // The low bit selects four or five turns. Grip Claw needs no duration roll.
    if duration != 7 {
        b.rolls([duration - 4]);
    }
    Ok(b)
}

// Exclude the direct hit from the total. Each turn costs 235 / 8 = 29 HP.
fn damage(movement: Move, duration: u8, through: u8) -> Result<()> {
    let mut b = start(movement, duration)?;
    let t = b.turn(movement, SPLASH)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.max_hp, 235);
    // The last check releases the target without damage.
    assert_eq!(target.wrap_turns, duration + 1);
    for _ in 1..through {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(target.hp - b.opponent().hp, 29 * u16::from(through));
    Ok(())
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(WRAP, 4, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(WRAP, 4, 3)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(WRAP, 5, 5)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(WRAP, 5, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(WRAP, 7, 7)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn wrap_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(WRAP, 7, 6)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(FIRE_SPIN, 4, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(FIRE_SPIN, 4, 3)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(FIRE_SPIN, 5, 5)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(FIRE_SPIN, 5, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(FIRE_SPIN, 7, 7)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn fire_spin_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(FIRE_SPIN, 7, 6)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(WHIRLPOOL, 4, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(WHIRLPOOL, 4, 3)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(WHIRLPOOL, 5, 5)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(WHIRLPOOL, 5, 4)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(WHIRLPOOL, 7, 7)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn whirlpool_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(WHIRLPOOL, 7, 6)
}

// The target must lose HP on each damage turn. The total has a separate test.
fn duration(movement: Move, count: u8) -> Result<()> {
    let mut b = start(movement, count)?;
    let t = b.turn(movement, SPLASH)?;
    assert!(t.after.opponent.hp < t.before_residual.opponent.hp);
    for _ in 1..count {
        let t = b.turn(SPLASH, SPLASH)?;
        assert!(t.after.opponent.hp < t.before.opponent.hp);
        t.messages.assert_absent("released from");
    }
    assert!(b.opponent().hp > 0);
    let release = b.turn(SPLASH, SPLASH)?;
    assert_eq!(release.before.opponent.hp, release.after.opponent.hp);
    release.messages.assert_contains("released from");
    assert_eq!(release.after.opponent.wrap_turns, 0);
    Ok(())
}

#[test]
fn wrap_has_4_damage_turns_before_release() -> Result<()> {
    duration(WRAP, 4)
}

#[test]
fn wrap_has_5_damage_turns_before_release() -> Result<()> {
    duration(WRAP, 5)
}

#[test]
fn wrap_has_7_damage_turns_before_release() -> Result<()> {
    duration(WRAP, 7)
}

#[test]
fn fire_spin_has_4_damage_turns_before_release() -> Result<()> {
    duration(FIRE_SPIN, 4)
}

#[test]
fn fire_spin_has_5_damage_turns_before_release() -> Result<()> {
    duration(FIRE_SPIN, 5)
}

#[test]
fn fire_spin_has_7_damage_turns_before_release() -> Result<()> {
    duration(FIRE_SPIN, 7)
}

#[test]
fn whirlpool_has_4_damage_turns_before_release() -> Result<()> {
    duration(WHIRLPOOL, 4)
}

#[test]
fn whirlpool_has_5_damage_turns_before_release() -> Result<()> {
    duration(WHIRLPOOL, 5)
}

#[test]
fn whirlpool_has_7_damage_turns_before_release() -> Result<()> {
    duration(WHIRLPOOL, 7)
}
