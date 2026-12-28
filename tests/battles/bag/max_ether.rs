use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_full_pp_to_tackle() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ETHER, Some(TACKLE))?;
    assert_eq!(b.player().pp(TACKLE), 35);
    Ok(())
}

#[test]
fn leaves_the_other_move_unchanged() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ETHER, Some(TACKLE))?;
    assert_eq!(b.player().pp(GROWL), 2);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::MAX_ETHER)?;
    b.choose_move(TACKLE)
        .expect_refusal(use_item(item::MAX_ETHER))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::MAX_ETHER)?, 1);
    Ok(())
}
