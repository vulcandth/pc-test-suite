use pc_test_suite::prelude::*;

#[test]
fn normal_attack_hits_a_ghost() -> Result<()> {
    let mut b = Battle::new(
        mon(URSALUNA, [TACKLE])
            .form(form::BLOODMOON)
            .ability(ability::MINDS_EYE),
        mon(GASTLY, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn ghost_blocks_the_same_attack_without_minds_eye() -> Result<()> {
    let mut b = Battle::new(
        mon(URSALUNA, [TACKLE]).ability(ability::GUTS),
        mon(GASTLY, [SPLASH]),
    )?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
