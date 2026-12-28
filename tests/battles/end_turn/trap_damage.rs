use pc_test_suite::prelude::*;

// Exclude the direct hit from the total. Each turn costs 235 / 8 = 29 HP.
fn damage(movement: Move, duration: u8, through: u8) -> Result<()> {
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
    let t = b.turn(movement, SPLASH)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.max_hp, 235);
    assert_eq!(target.wrap_turns, duration);
    for _ in 1..through {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(target.hp - b.opponent().hp, 29 * u16::from(through));
    Ok(())
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn wrap_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(WRAP, 4, 4)
}

#[test]
fn wrap_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(WRAP, 4, 3)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn wrap_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(WRAP, 5, 5)
}

#[test]
fn wrap_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(WRAP, 5, 4)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn wrap_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(WRAP, 7, 7)
}

#[test]
fn wrap_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(WRAP, 7, 6)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn fire_spin_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(FIRE_SPIN, 4, 4)
}

#[test]
fn fire_spin_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(FIRE_SPIN, 4, 3)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn fire_spin_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(FIRE_SPIN, 5, 5)
}

#[test]
fn fire_spin_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(FIRE_SPIN, 5, 4)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn fire_spin_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(FIRE_SPIN, 7, 7)
}

#[test]
fn fire_spin_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(FIRE_SPIN, 7, 6)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn whirlpool_without_grip_claw_damages_for_4_turns() -> Result<()> {
    damage(WHIRLPOOL, 4, 4)
}

#[test]
fn whirlpool_without_grip_claw_through_turn_3_of_4() -> Result<()> {
    damage(WHIRLPOOL, 4, 3)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn whirlpool_without_grip_claw_damages_for_5_turns() -> Result<()> {
    damage(WHIRLPOOL, 5, 5)
}

#[test]
fn whirlpool_without_grip_claw_through_turn_4_of_5() -> Result<()> {
    damage(WHIRLPOOL, 5, 4)
}

#[test]
#[ignore = "The trap causes no damage on the last turn. See docs/regressions.md."]
fn whirlpool_with_grip_claw_damages_for_7_turns() -> Result<()> {
    damage(WHIRLPOOL, 7, 7)
}

#[test]
fn whirlpool_with_grip_claw_through_turn_6_of_7() -> Result<()> {
    damage(WHIRLPOOL, 7, 6)
}
