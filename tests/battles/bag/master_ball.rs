use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn full_hp_eevee_has_rate_255() -> Result<()> {
    rate(wild(), item::MASTER_BALL, 255)
}

#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(item::MASTER_BALL)
}
