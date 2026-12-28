use pc_test_suite::prelude::*;

#[test]
fn lowers_target_attack_one_stage() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}

#[test]
fn clear_amulet_prevents_the_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [GROWL]),
        mon(MAGIKARP, [SPLASH]).item(item::CLEAR_AMULET),
    )?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
