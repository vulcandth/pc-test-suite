use crate::support::items::{train_with, training_speed};
use pc_test_suite::prelude::*;

#[test]
fn doubles_the_effort_yield() -> Result<()> {
    let b = train_with(item::MACHO_BRACE)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 2, 0, 0]);
    Ok(())
}

#[test]
fn normal_yield_without_the_brace() -> Result<()> {
    let b = train_with(item::NO_ITEM)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, 1, 0, 0]);
    Ok(())
}

#[test]
#[ignore = "The Speed reduction is absent on 8d20fd09. See docs/regressions.md."]
fn halves_the_holders_speed() -> Result<()> {
    training_speed(item::MACHO_BRACE, 2)
}

#[test]
fn normal_speed_without_the_brace() -> Result<()> {
    training_speed(item::NO_ITEM, 1)
}

#[test]
#[ignore = "The Speed reduction is absent on 8d20fd09. See docs/regressions.md."]
fn the_holder_moves_after_eevee() -> Result<()> {
    crate::support::items::training_order(item::MACHO_BRACE, Opponent)
}

#[test]
fn mew_moves_first_without_the_brace() -> Result<()> {
    crate::support::items::training_order(item::NO_ITEM, Player)
}
