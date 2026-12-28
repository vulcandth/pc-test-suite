use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_60_hp() -> Result<()> {
    bag::heal(item::ENERGYPOWDER, 60)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::ENERGYPOWDER)
}

#[test]
fn the_bitter_taste_decreases_friendship() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(10).happiness(70), item::ENERGYPOWDER)?;
    assert!(b.happiness(Player, 1)? < 70);
    Ok(())
}
