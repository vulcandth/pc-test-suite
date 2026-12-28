use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn adds_ten_pp_to_tackle() -> Result<()> {
    let b = bag::restore_pp(item::LEPPA_BERRY, Some(TACKLE))?;
    assert_eq!(b.player().pp(TACKLE), 13);
    Ok(())
}

#[test]
fn leaves_the_other_move_unchanged() -> Result<()> {
    let b = bag::restore_pp(item::LEPPA_BERRY, Some(TACKLE))?;
    assert_eq!(b.player().pp(GROWL), 2);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::LEPPA_BERRY)?;
    b.choose_move(TACKLE)
        .expect_refusal(use_item(item::LEPPA_BERRY))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::LEPPA_BERRY)?, 1);
    Ok(())
}
