use crate::support::hit_caterpie;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_confuses() -> Result<()> {
    let b = hit_caterpie(DYNAMICPUNCH, ability::RUN_AWAY)?;
    assert!(b.opponent().confused());
    Ok(())
}

#[test]
fn shield_dust_prevents_confusion() -> Result<()> {
    let b = hit_caterpie(DYNAMICPUNCH, ability::SHIELD_DUST)?;
    assert!(!b.opponent().confused());
    Ok(())
}
