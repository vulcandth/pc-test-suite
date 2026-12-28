use crate::support::items::{train_with, training, training_speed};
use pc_test_suite::prelude::*;

#[test]
fn adds_eight_hp_effort_values() -> Result<()> {
    let b = train_with(item::POWER_WEIGHT)?;
    assert_eq!(b.evs(Player, 1)?, [8, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn only_the_normal_speed_yield_without_the_item() -> Result<()> {
    let b = train_with(item::NO_ITEM)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
fn stops_at_the_stat_limit() -> Result<()> {
    let lead = mon(MEW, [QUICK_ATTACK])
        .item(item::POWER_WEIGHT)
        .evs([250, 0, 0, 0, 0, 0]);
    let mut b = training(lead, mon(EEVEE, [TACKLE]))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?[0], 252);
    Ok(())
}

#[test]
#[ignore = "The Speed reduction is absent on 8d20fd09. See docs/regressions.md."]
fn halves_the_holders_speed() -> Result<()> {
    training_speed(item::POWER_WEIGHT, 2)
}

#[test]
#[ignore = "The Speed reduction is absent on 8d20fd09. See docs/regressions.md."]
fn the_holder_moves_after_eevee() -> Result<()> {
    crate::support::items::training_order(item::POWER_WEIGHT, Opponent)
}
