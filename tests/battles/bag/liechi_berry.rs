use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn cannot_apply_the_held_effect_from_the_bag() -> Result<()> {
    bag::berry_no_effect(item::LIECHI_BERRY)
}

#[test]
fn an_oran_berry_works_in_the_same_turn() -> Result<()> {
    bag::berry_control(item::LIECHI_BERRY)
}
