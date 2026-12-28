use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn full_hp_eevee_has_rate_15() -> Result<()> {
    rate(wild(), item::PREMIER_BALL, 15)
}

#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(item::PREMIER_BALL)
}

#[test]
fn the_party_record_has_the_correct_ball() -> Result<()> {
    recorded(item::PREMIER_BALL)
}
