use crate::support::hit_caterpie;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_lowers_speed() -> Result<()> {
    let b = hit_caterpie(BULLDOZE, ability::RUN_AWAY)?;
    assert_eq!(b.opponent().stage(Speed), -1);
    Ok(())
}

#[test]
fn shield_dust_prevents_the_drop() -> Result<()> {
    let b = hit_caterpie(BULLDOZE, ability::SHIELD_DUST)?;
    assert_eq!(b.opponent().stage(Speed), 0);
    Ok(())
}
