use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn no_change_to_the_catch_rate() -> Result<()> {
    rate(wild(), item::FRIEND_BALL, 15)
}

#[test]
fn sets_friendship_to_150() -> Result<()> {
    let b = caught(item::FRIEND_BALL, mon(EEVEE, [SPLASH]).happiness(70))?;
    assert_eq!(b.happiness(Player, 2)?, 150);
    Ok(())
}

#[test]
fn a_poke_ball_preserves_friendship() -> Result<()> {
    let b = caught(item::POKE_BALL, mon(EEVEE, [SPLASH]).happiness(70))?;
    assert_eq!(b.happiness(Player, 2)?, 70);
    Ok(())
}
