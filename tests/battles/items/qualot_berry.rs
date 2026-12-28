use crate::support::items::item_loss;
use pc_test_suite::prelude::*;

#[test]
fn bug_bite_leaves_the_berry_in_place() -> Result<()> {
    let b = item_loss(item::QUALOT_BERRY, BUG_BITE)?;
    assert_eq!(b.opponent().item, item::QUALOT_BERRY);
    Ok(())
}

#[test]
fn knock_off_can_remove_the_berry() -> Result<()> {
    let b = item_loss(item::QUALOT_BERRY, KNOCK_OFF)?;
    assert_eq!(b.opponent().item, item::NO_ITEM);
    Ok(())
}
