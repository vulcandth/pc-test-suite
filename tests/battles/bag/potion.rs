use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_20_hp() -> Result<()> {
    bag::heal(item::POTION, 20)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::POTION)
}

#[test]
fn friendship_stays_the_same() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(10).happiness(70), item::POTION)?;
    assert_eq!(b.happiness(Player, 1)?, 70);
    Ok(())
}

#[test]
fn stops_at_maximum_hp() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(174), item::POTION)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
