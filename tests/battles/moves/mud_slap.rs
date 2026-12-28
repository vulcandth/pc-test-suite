use crate::support::hit_caterpie;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_lowers_accuracy() -> Result<()> {
    let b = hit_caterpie(MUD_SLAP, ability::RUN_AWAY)?;
    assert_eq!(b.opponent().stage(Accuracy), -1);
    Ok(())
}

#[test]
fn shield_dust_prevents_the_drop() -> Result<()> {
    let b = hit_caterpie(MUD_SLAP, ability::SHIELD_DUST)?;
    assert_eq!(b.opponent().stage(Accuracy), 0);
    Ok(())
}
