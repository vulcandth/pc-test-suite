use pc_test_suite::prelude::*;

fn attack(setup: Move) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [setup, TACKLE]), mon(GASTLY, [SPLASH]))?;
    b.turn(setup, SPLASH)?;
    b.turn(TACKLE, SPLASH)?;
    Ok(b)
}

#[test]
fn allows_tackle_to_hit_a_ghost() -> Result<()> {
    let b = attack(FORESIGHT)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}

#[test]
fn the_ghost_stays_immune_without_foresight() -> Result<()> {
    let b = attack(SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
