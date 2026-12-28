use crate::support::hit_caterpie;
use pc_test_suite::prelude::*;

#[test]
fn a_hit_paralyzes() -> Result<()> {
    let b = hit_caterpie(ZAP_CANNON, ability::RUN_AWAY)?;
    assert_eq!(b.opponent().status, Status::Paralysis);
    Ok(())
}

#[test]
fn shield_dust_prevents_paralysis() -> Result<()> {
    let b = hit_caterpie(ZAP_CANNON, ability::SHIELD_DUST)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}
