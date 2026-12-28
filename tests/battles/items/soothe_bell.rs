use crate::support::items::training;
use pc_test_suite::{Item, prelude::*};

fn level_up(held: Item, happiness: u8) -> Result<Battle> {
    let lead = mon(MEW, [QUICK_ATTACK])
        .item(held)
        .happiness(happiness)
        .xp_to_next(1);
    let mut b = training(lead, mon(EEVEE, [TACKLE]))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().level, 51);
    Ok(b)
}
#[test]
fn increases_the_friendship_gain() -> Result<()> {
    let b = level_up(item::SOOTHE_BELL, 70)?;
    let normal = level_up(item::NO_ITEM, 70)?;
    assert!(b.happiness(Player, 1)? > normal.happiness(Player, 1)?);
    Ok(())
}

#[test]
fn does_not_exceed_maximum_friendship() -> Result<()> {
    let b = level_up(item::SOOTHE_BELL, 255)?;
    assert_eq!(b.happiness(Player, 1)?, 255);
    Ok(())
}

#[test]
fn no_bonus_without_a_level_increase() -> Result<()> {
    let mut b = training(
        mon(MEW, [QUICK_ATTACK]).item(item::SOOTHE_BELL),
        mon(EEVEE, [TACKLE]),
    )?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.happiness(Player, 1)?, 70);
    Ok(())
}
