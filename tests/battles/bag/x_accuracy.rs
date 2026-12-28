use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn raises_accuracy_by_two() -> Result<()> {
    bag::stat(item::X_ACCURACY, Accuracy, 2)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_ACCURACY, Attack, 0)
}
