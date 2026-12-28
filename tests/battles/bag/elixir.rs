use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn adds_ten_pp_to_tackle() -> Result<()> {
    let b = bag::restore_pp(item::ELIXIR, None)?;
    assert_eq!(b.player().pp(TACKLE), 13);
    Ok(())
}

#[test]
fn also_restores_growl() -> Result<()> {
    let b = bag::restore_pp(item::ELIXIR, None)?;
    assert_eq!(b.player().pp(GROWL), 12);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::ELIXIR)?;
    b.expect_refusal(use_item(item::ELIXIR))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::ELIXIR)?, 1);
    Ok(())
}
