use crate::support::moves::recoil;
use pc_test_suite::prelude::*;

#[test]
fn recoil_costs_one_quarter_of_damage() -> Result<()> {
    let b = recoil(TAKE_DOWN, ability::UNNERVE)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(b.player().max_hp - b.player().hp, loss / 4);
    Ok(())
}

#[test]
fn rock_head_prevents_recoil() -> Result<()> {
    let b = recoil(TAKE_DOWN, ability::ROCK_HEAD)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
