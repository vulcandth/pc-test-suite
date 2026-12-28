use pc_test_suite::prelude::*;

#[test]
fn attack_cannot_fall_below_minus_six() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [CHARM]), mon(MAGIKARP, [SPLASH]))?;
    for _ in 0..4 {
        b.turn(CHARM, SPLASH)?;
    }
    assert_eq!(b.opponent().stage(Attack), -6);
    Ok(())
}

#[test]
fn lowers_attack_by_two_stages() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [CHARM]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(CHARM, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -2);
    Ok(())
}

#[test]
fn clear_amulet_prevents_the_drop() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [CHARM]),
        mon(MAGIKARP, [SPLASH]).item(item::CLEAR_AMULET),
    )?;
    b.turn(CHARM, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 0);
    Ok(())
}
