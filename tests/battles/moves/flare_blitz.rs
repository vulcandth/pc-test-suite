use crate::support::{effect_roll, moves::recoil};
use pc_test_suite::prelude::*;

#[test]
fn burns_on_roll_9() -> Result<()> {
    let b = effect_roll(FLARE_BLITZ, 9)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn no_burn_on_roll_10() -> Result<()> {
    let b = effect_roll(FLARE_BLITZ, 10)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn recoil_costs_one_third_of_damage() -> Result<()> {
    let b = recoil(FLARE_BLITZ, ability::UNNERVE)?;
    let loss = b.opponent().max_hp - b.opponent().hp;
    assert_eq!(b.player().max_hp - b.player().hp, loss / 3);
    Ok(())
}

#[test]
fn rock_head_prevents_recoil() -> Result<()> {
    let b = recoil(FLARE_BLITZ, ability::ROCK_HEAD)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
