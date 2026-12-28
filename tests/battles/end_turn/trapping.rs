use ability::{CUTE_CHARM, MAGIC_GUARD};
use pc_test_suite::prelude::*;

fn trap(movement: Move, ability: Ability) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::new(
        mon(MAGIKARP, [movement, SPLASH])
            .level(5)
            .item(item::GRIP_CLAW),
        [
            mon(CLEFAIRY, [SPLASH]).ability(ability),
            mon(EEVEE, [SPLASH]),
        ],
    )?;
    let t = b.roll_in(100, 0).turn(movement, SPLASH)?;
    assert!(t.before_residual.opponent.hp < t.before.opponent.hp);
    assert_eq!(t.before_residual.opponent.wrap_turns, 8);
    Ok((b, t))
}

fn duration(movement: Move, ability: Ability) -> Result<()> {
    let (b, _) = trap(movement, ability)?;
    assert_eq!(b.opponent().wrap_turns, 7);
    Ok(())
}

fn residual(movement: Move, ability: Ability, damage: bool) -> Result<()> {
    let (_b, t) = trap(movement, ability)?;
    let expected = if damage {
        t.before.opponent.max_hp / 8
    } else {
        0
    };
    assert_eq!(
        t.before_residual.opponent.hp - t.after.opponent.hp,
        expected
    );
    Ok(())
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn wrap_counts_down_with_magic_guard() -> Result<()> {
    duration(WRAP, MAGIC_GUARD)
}

#[test]
fn wrap_counts_down_with_cute_charm() -> Result<()> {
    duration(WRAP, CUTE_CHARM)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_prevents_wrap_residual_damage() -> Result<()> {
    residual(WRAP, MAGIC_GUARD, false)
}

#[test]
fn cute_charm_permits_wrap_residual_damage() -> Result<()> {
    residual(WRAP, CUTE_CHARM, true)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn fire_spin_counts_down_with_magic_guard() -> Result<()> {
    duration(FIRE_SPIN, MAGIC_GUARD)
}

#[test]
fn fire_spin_counts_down_with_cute_charm() -> Result<()> {
    duration(FIRE_SPIN, CUTE_CHARM)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_prevents_fire_spin_residual_damage() -> Result<()> {
    residual(FIRE_SPIN, MAGIC_GUARD, false)
}

#[test]
fn cute_charm_permits_fire_spin_residual_damage() -> Result<()> {
    residual(FIRE_SPIN, CUTE_CHARM, true)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn whirlpool_counts_down_with_magic_guard() -> Result<()> {
    duration(WHIRLPOOL, MAGIC_GUARD)
}

#[test]
fn whirlpool_counts_down_with_cute_charm() -> Result<()> {
    duration(WHIRLPOOL, CUTE_CHARM)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_prevents_whirlpool_residual_damage() -> Result<()> {
    residual(WHIRLPOOL, MAGIC_GUARD, false)
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn cute_charm_permits_whirlpool_residual_damage() -> Result<()> {
    residual(WHIRLPOOL, CUTE_CHARM, true)
}

fn after(ability: Ability, turn: u8) -> Result<Battle> {
    let (mut b, _) = trap(WRAP, ability)?;
    for _ in 1..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    Ok(b)
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_cannot_switch_after_six_turns() -> Result<()> {
    let b = after(MAGIC_GUARD, 6)?;
    let reason = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(reason.to_string().contains("trapped"));
    Ok(())
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_can_switch_after_eight_turns() -> Result<()> {
    let b = after(MAGIC_GUARD, 8)?;
    assert!(
        b.check_action(Opponent, switch(2)).is_ok(),
        "Wrap still prevents a switch after eight turns"
    );
    Ok(())
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_gets_a_release_message() -> Result<()> {
    let b = after(MAGIC_GUARD, 8)?;
    assert!(
        b.messages().contains("released from Wrap"),
        "No release message on turn eight"
    );
    Ok(())
}

#[test]
fn cute_charm_cannot_switch_after_six_turns() -> Result<()> {
    let b = after(CUTE_CHARM, 6)?;
    let reason = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(reason.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn cute_charm_can_switch_after_eight_turns() -> Result<()> {
    let b = after(CUTE_CHARM, 8)?;
    assert!(
        b.check_action(Opponent, switch(2)).is_ok(),
        "Wrap still prevents a switch after eight turns"
    );
    Ok(())
}

#[test]
#[ignore = "The game stops during the first binding check. See docs/regressions.md."]
fn magic_guard_cannot_switch_after_seven_turns() -> Result<()> {
    let b = after(MAGIC_GUARD, 7)?;
    let reason = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(reason.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn cute_charm_cannot_switch_after_seven_turns() -> Result<()> {
    let b = after(CUTE_CHARM, 7)?;
    let reason = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(reason.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn cute_charm_gets_a_release_message() -> Result<()> {
    let b = after(CUTE_CHARM, 8)?;
    assert!(
        b.messages().contains("released from Wrap"),
        "No release message on turn eight"
    );
    Ok(())
}
