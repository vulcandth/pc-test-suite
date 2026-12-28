use crate::support::moves::recoil;
use pc_test_suite::prelude::*;

#[test]
#[ignore = "The reference game uses one quarter. Check the intended Brave Bird rule"]
fn recoil_costs_one_third_of_damage() -> Result<()> {
    let b = recoil(BRAVE_BIRD, ability::UNNERVE)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(b.player().max_hp - b.player().hp, loss / 3);
    Ok(())
}

#[test]
fn rock_head_prevents_recoil() -> Result<()> {
    let b = recoil(BRAVE_BIRD, ability::ROCK_HEAD)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn a_hit_costs_hp_without_rock_head() -> Result<()> {
    let b = recoil(BRAVE_BIRD, ability::UNNERVE)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
