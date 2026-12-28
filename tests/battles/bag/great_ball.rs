use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn full_hp_eevee_has_rate_22() -> Result<()> {
    rate(wild(), item::GREAT_BALL, 22)
}

#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(item::GREAT_BALL)
}

#[test]
fn the_party_record_has_the_correct_ball() -> Result<()> {
    recorded(item::GREAT_BALL)
}
