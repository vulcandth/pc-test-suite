use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_120_hp() -> Result<()> {
    bag::heal(item::ENERGY_ROOT, 120)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::ENERGY_ROOT)
}

#[test]
fn the_bitter_taste_decreases_friendship() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(10).happiness(70), item::ENERGY_ROOT)?;
    assert!(b.happiness(Player, 1)? < 70);
    Ok(())
}
