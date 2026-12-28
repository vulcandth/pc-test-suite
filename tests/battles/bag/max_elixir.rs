use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn restores_full_pp_to_tackle() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ELIXIR, None)?;
    assert_eq!(b.player().pp(TACKLE), 35);
    Ok(())
}

#[test]
fn also_restores_growl() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ELIXIR, None)?;
    assert_eq!(b.player().pp(GROWL), 40);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::MAX_ELIXIR)?;
    b.expect_refusal(use_item(item::MAX_ELIXIR))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::MAX_ELIXIR)?, 1);
    Ok(())
}
