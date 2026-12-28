use crate::support::moves::trap;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_blocks_the_next_switch() -> Result<()> {
    let (b, _) = trap(FIRE_SPIN, 89)?;
    let error = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(error.to_string().contains("trapped"));
    Ok(())
}

#[test]
fn a_miss_allows_a_switch() -> Result<()> {
    let (b, _) = trap(FIRE_SPIN, 90)?;
    b.check_action(Opponent, switch(2))?;
    Ok(())
}

#[test]
fn takes_one_eighth_of_max_hp_after_the_hit() -> Result<()> {
    let (_b, t) = trap(FIRE_SPIN, 89)?;
    let target = t.before_residual.opponent;
    assert_eq!(target.hp - t.after.opponent.hp, target.max_hp / 8);
    Ok(())
}

#[test]
fn no_residual_damage_on_a_miss() -> Result<()> {
    let (b, _) = trap(FIRE_SPIN, 90)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn a_trap_expires_after_four_or_five_turns() -> Result<()> {
    let (mut b, _) = trap(FIRE_SPIN, 89)?;
    assert!((3..=4).contains(&b.opponent().wrap_turns));
    for _ in 0..b.opponent().wrap_turns {
        b.turn(SPLASH, SPLASH)?;
    }
    b.check_action(Opponent, switch(2))?;
    Ok(())
}
