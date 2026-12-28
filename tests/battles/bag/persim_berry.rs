use crate::support::bag;
use pc_test_suite::prelude::*;

#[test]
fn ends_confusion() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [CONFUSE_RAY, SPLASH]))
        .bag([(item::PERSIM_BERRY, 1)])
        .start()?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    b.turn(use_item(item::PERSIM_BERRY), SPLASH)?;
    assert!(!b.player().confused());
    assert_eq!(b.quantity(item::PERSIM_BERRY)?, 0);
    Ok(())
}

#[test]
fn no_use_without_confusion() -> Result<()> {
    let b = bag::refused(mon(MEW, [SPLASH]), item::PERSIM_BERRY)?;
    assert!(!b.player().confused());
    Ok(())
}
