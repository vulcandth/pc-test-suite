use crate::support::capture::*;
use pc_test_suite::prelude::*;

#[test]
fn increases_the_rate_after_a_prior_capture() -> Result<()> {
    rate(wild().caught_before(), item::REPEAT_BALL, 52)
}

#[test]
fn no_bonus_for_a_first_capture() -> Result<()> {
    rate(wild(), item::REPEAT_BALL, 15)
}
