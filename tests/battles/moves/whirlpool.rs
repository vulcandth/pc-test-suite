use crate::support::moves::trap;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_blocks_the_next_switch() -> Result<()> {
    let (b, _) = trap(WHIRLPOOL, 89)?;
    let error = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(error.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn a_miss_allows_a_switch() -> Result<()> {
    let (b, _) = trap(WHIRLPOOL, 90)?;
    b.check_action(Opponent, switch(2))?;
    Ok(())
}

#[test]
#[ignore = "The binding damage depends on the current HP. See docs/regressions.md."]
fn takes_one_eighth_of_max_hp_after_the_hit() -> Result<()> {
    let (_b, t) = trap(WHIRLPOOL, 89)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 8);
    Ok(())
}

#[test]
fn no_residual_damage_on_a_miss() -> Result<()> {
    let (b, _) = trap(WHIRLPOOL, 90)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn a_trap_releases_the_target_after_four_or_five_damage_turns() -> Result<()> {
    let (mut b, _) = trap(WHIRLPOOL, 89)?;
    let left = b.opponent().wrap_turns;
    assert!((4..=5).contains(&left));
    for _ in 1..left {
        b.turn(SPLASH, SPLASH)?;
    }
    assert!(b.check_action(Opponent, switch(2)).is_err());
    let hp = b.opponent().hp;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().hp, hp);
    assert_eq!(b.opponent().wrap_turns, 0);
    b.check_action(Opponent, switch(2))?;
    Ok(())
}
