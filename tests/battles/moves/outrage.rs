use crate::support::moves::rampage;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_locks_the_next_action() -> Result<()> {
    let b = rampage(OUTRAGE, 0)?;
    let e = b.check_action(Player, SPLASH).unwrap_err();
    assert!(e.to_string().contains("locked"));
    Ok(())
}

#[test]
fn a_protected_target_prevents_the_lock() -> Result<()> {
    let mut b = Battle::new(mon(MACHOP, [OUTRAGE, SPLASH]), mon(SNORLAX, [PROTECT]))?;
    b.turn(OUTRAGE, PROTECT)?;
    b.check_action(Player, SPLASH)?;
    Ok(())
}

#[test]
fn the_last_hit_causes_confusion() -> Result<()> {
    let mut b = rampage(OUTRAGE, 0)?;
    b.turn(Continue, SPLASH)?;
    assert!(b.player().confused());
    Ok(())
}

#[test]
fn no_confusion_before_the_third_hit_of_three() -> Result<()> {
    let mut b = rampage(OUTRAGE, 1)?;
    b.turn(Continue, SPLASH)?;
    assert!(!b.player().confused());
    Ok(())
}

#[test]
fn a_third_hit_unlocks_other_moves() -> Result<()> {
    let mut b = rampage(OUTRAGE, 1)?;
    b.turn(Continue, SPLASH)?;
    b.turn(Continue, SPLASH)?;
    b.check_action(Player, SPLASH)?;
    Ok(())
}

#[test]
fn the_second_hit_costs_no_extra_pp() -> Result<()> {
    let mut b = rampage(OUTRAGE, 0)?;
    let pp = b.player().pp(OUTRAGE);
    b.turn(Continue, SPLASH)?;
    assert_eq!(b.player().pp(OUTRAGE), pp);
    Ok(())
}
